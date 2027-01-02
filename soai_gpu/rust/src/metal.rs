// Rozmowa z kartą graficzną przez Metal. Procesor i karta mają na komputerach Apple wspólną pamięć, więc tablic
// nie trzeba kopiować: procesor wypełnia je przed wysłaniem pracy, a czyta po jej zakończeniu.
use objc2::{rc::Retained, runtime::ProtocolObject};
use objc2_foundation::NSString;
use objc2_metal::*;
use std::{collections::HashMap, ffi::c_void, ptr::NonNull};

pub struct Card {
    device: Retained<ProtocolObject<dyn MTLDevice>>,
    queue: Retained<ProtocolObject<dyn MTLCommandQueue>>,
    kernels: HashMap<&'static str, Retained<ProtocolObject<dyn MTLComputePipelineState>>>,
}

const KERNELS: [&str; 23] = [
    "multiply", "multiply_plain_plain", "multiply_plain_turned", "multiply_turned_plain", "multiply_turned_turned",
    "describe", "normalize", "look_shares", "add_part", "positive", "token_errors", "score_errors", "times", "where_positive",
    "normalize_back", "column_sums", "norm_slopes", "look_back", "token_slopes", "place_slopes", "random_mask", "adam", "fill",
];

// Tablica na karcie. Jej długość jest w liczbach, a nie w bajtach.
pub struct Buffer<T> {
    raw: Retained<ProtocolObject<dyn MTLBuffer>>,
    len: usize,
    kind: std::marker::PhantomData<T>,
}

// Dane, które wolno wysłać na kartę: same liczby po 4 bajty, bez dziur.
pub unsafe trait Plain: Copy {}
unsafe impl Plain for f32 {}
unsafe impl Plain for u32 {}

impl Card {
    // None, gdy komputer nie ma karty, która umie mnożyć kwadraty 8 na 8. Umieją to wszystkie od Apple M1.
    pub fn new() -> Option<Card> {
        let device = MTLCreateSystemDefaultDevice()?;
        if !device.supportsFamily(MTLGPUFamily::Apple7) {
            return None;
        }
        let queue = device.newCommandQueue()?;
        let source = NSString::from_str(include_str!("kernels.metal"));
        let library = device.newLibraryWithSource_options_error(&source, None).unwrap_or_else(|e| panic!("kernels.metal: {}", e.localizedDescription()));
        let kernels = KERNELS.iter().map(|&name| {
            let function = library.newFunctionWithName(&NSString::from_str(name)).unwrap_or_else(|| panic!("nie ma kernela {name}"));
            let kernel = device.newComputePipelineStateWithFunction_error(&function).unwrap_or_else(|e| panic!("{name}: {}", e.localizedDescription()));
            (name, kernel)
        });
        let kernels = kernels.collect();
        Some(Card { device, queue, kernels })
    }

    // Tablica zer. TooBig, gdy na karcie nie ma na nią miejsca.
    pub fn buffer<T: Plain>(&self, len: usize) -> Result<Buffer<T>, &'static str> {
        let bytes = len.max(1) * size_of::<T>();
        if bytes > self.device.maxBufferLength() {
            return Err("TooBig");
        }
        let raw = self.device.newBufferWithLength_options(bytes, MTLResourceOptions::StorageModeShared).ok_or("TooBig")?;
        Ok(Buffer { raw, len, kind: std::marker::PhantomData })
    }

    pub fn filled<T: Plain>(&self, values: &[T]) -> Result<Buffer<T>, &'static str> {
        let out = self.buffer(values.len())?;
        // Tablica jest nowa, więc karta jeszcze jej nie używa.
        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), out.raw.contents().as_ptr().cast(), values.len()) };
        Ok(out)
    }

    // Zapisuje kolejne działania i wysyła je razem. Karta wykonuje je po kolei.
    pub fn send(&self, write: impl FnOnce(&Work)) -> Sent {
        let commands = self.queue.commandBuffer().expect("karta nie przyjmuje pracy");
        let encoder = commands.computeCommandEncoder().expect("karta nie przyjmuje pracy");
        write(&Work { card: self, encoder: &encoder });
        encoder.endEncoding();
        commands.commit();
        Sent { commands }
    }
}

// Praca wysłana na kartę.
pub struct Sent {
    commands: Retained<ProtocolObject<dyn MTLCommandBuffer>>,
}

impl Sent {
    pub fn wait(&self) {
        self.commands.waitUntilCompleted();
        if let Some(e) = self.commands.error() {
            panic!("karta graficzna nie skończyła liczyć: {}", e.localizedDescription());
        }
    }
}

impl<T: Plain> Buffer<T> {
    pub fn len(&self) -> usize {
        self.len
    }

    // Wołaj dopiero, gdy karta skończyła pisać do tej tablicy (Sent::wait).
    pub fn read(&self) -> Vec<T> {
        unsafe { std::slice::from_raw_parts(self.raw.contents().as_ptr().cast::<T>(), self.len) }.to_vec()
    }
}

pub struct Work<'a> {
    card: &'a Card,
    encoder: &'a ProtocolObject<dyn MTLComputeCommandEncoder>,
}

// Tablica od podanego miejsca: parametr kernela.
pub struct Slot<'a>(&'a ProtocolObject<dyn MTLBuffer>, usize);

impl<T: Plain> Buffer<T> {
    pub fn from(&self, start: usize) -> Slot<'_> {
        assert!(start <= self.len, "miejsce {start} poza tablicą o długości {}", self.len);
        Slot(&self.raw, start * size_of::<T>())
    }
}

impl<'a, T: Plain> From<&'a Buffer<T>> for Slot<'a> {
    fn from(b: &'a Buffer<T>) -> Slot<'a> {
        b.from(0)
    }
}

impl Work<'_> {
    // Uruchamia kernel raz dla każdego punktu z grid, a rozmiar grupy wątków dobiera sam.
    pub fn each(&self, name: &str, slots: &[Slot], numbers: &[u32], grid: [usize; 3]) {
        let kernel = self.start(name, slots, numbers);
        let (wide, most) = (kernel.threadExecutionWidth(), kernel.maxTotalThreadsPerThreadgroup());
        let across = most.min(if grid[1] * grid[2] == 1 { most } else { wide }).min(grid[0].max(1));
        let down = (most / across).min(grid[1].max(1)).min(if grid[1] * grid[2] == 1 { 1 } else { wide });
        self.encoder.dispatchThreads_threadsPerThreadgroup(side(grid), side([across, down, 1]));
    }

    // Uruchamia grupy po tyle wątków, ile karta liczy naraz.
    pub fn groups(&self, name: &str, slots: &[Slot], numbers: &[u32], grid: [usize; 3]) {
        let kernel = self.start(name, slots, numbers);
        self.encoder.dispatchThreadgroups_threadsPerThreadgroup(side(grid), side([kernel.threadExecutionWidth(), 1, 1]));
    }

    // Parametry kernela: najpierw tablice, a za nimi liczby.
    fn start(&self, name: &str, slots: &[Slot], numbers: &[u32]) -> &ProtocolObject<dyn MTLComputePipelineState> {
        let kernel = &self.card.kernels[name];
        self.encoder.setComputePipelineState(kernel);
        unsafe {
            for (i, slot) in slots.iter().enumerate() {
                self.encoder.setBuffer_offset_atIndex(Some(slot.0), slot.1, i);
            }
            if let Some(first) = numbers.first() {
                self.encoder.setBytes_length_atIndex(NonNull::from(first).cast::<c_void>(), size_of_val(numbers), slots.len());
            }
        }
        kernel
    }
}

fn side(grid: [usize; 3]) -> MTLSize {
    MTLSize { width: grid[0], height: grid[1], depth: grid[2] }
}
