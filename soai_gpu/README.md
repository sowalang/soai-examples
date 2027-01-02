# soai_gpu

Biblioteka w Ruście, która uczy model języka z [soai](https://github.com/sowalang/soai) na karcie graficznej komputera Apple i pisze nim tekst. Używa jej program [mini_gpt_gpu](../mini_gpt_gpu/).

Jest w Ruście, bo Sowa nie umie jeszcze liczyć na karcie graficznej. Kompilator Sowy nie sprawdza takiego kodu, więc ostrzega o nim przy każdym uruchomieniu. Biblioteka nie czyta plików i nie łączy się z siecią: dostaje liczby, liczy i oddaje liczby.

- [src/soai_gpu.sowa](src/soai_gpu.sowa): trzy funkcje, które widzi program: `train_text` uczy model, `text_error` mówi, jak źle zgaduje tekst, a `write_text` dopisuje nim dalszy ciąg.
- [rust/src/lib.rs](rust/src/lib.rs): sprawdzenie danych.
- [rust/src/model.rs](rust/src/model.rs): kolejność działań: model od wejścia do wyniku, z powrotem do poprawek wag, sama zmiana wag i pisanie.
- [rust/src/kernels.metal](rust/src/kernels.metal): wzory, czyli kod, który działa na karcie.
- [rust/src/metal.rs](rust/src/metal.rs): rozmowa z kartą przez Metal, czyli odpowiednik CUDA na komputerach Apple.
- [rust/src/numbers.rs](rust/src/numbers.rs): pliki `.npy`, losowanie i wybór następnego znaku, takie same jak w `soai`.

## Ograniczenia

- Działa na macOS z procesorem Apple (M1 albo nowszym). Na innych komputerach wszystkie funkcje zwracają `NoGpu`.
- Liczy na liczbach 32-bitowych, a `soai` na 64-bitowych, więc wyniki różnią się na dalszych miejscach.
- `write_text` liczy każdy nowy znak od nowa z ostatnich `window` znaków. Nie pamięta niczego z poprzedniego znaku, więc pisze wolniej, niż mogłaby.
- Umie tylko model `soai.TextModel`. Własnych działań na karcie nie da się nią napisać.
- Program z biblioteką w Ruście liczy resztę w jednym wątku. Dlatego `mini_gpt`, który używa wielu wątków, jej nie ma.

## Zmiany w bibliotece

```sh
sowa check soai_gpu
sowa test --release soai_gpu
sowa test --release mini_gpt_gpu
```

Czy karta daje to samo co procesor, sprawdzają testy `mini_gpt_gpu`, bo biblioteka w Ruście nie może używać `soai`.

Jak opisać PR, mówi [Opis PR w Sowie](https://github.com/sowalang/sowa/blob/main/docs/pull-requests.md).
