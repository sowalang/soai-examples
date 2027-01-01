# hidden_digits

Zadanie [„Piksele”](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/3_etap/piksele) z III Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez PyTorcha, numpy i kodu w Ruście. Z obrazu z odręczną cyfrą zostało tylko 10 pikseli, a program ma zgadnąć, jaka to cyfra. Do nauki ma 500 takich obrazów i gotową sieć, która zna całe cyfry.

Wynik na 2000 obrazach walidacyjnych z zadania:

```
$ sowa run --release hidden_digits -- data
Dobre odpowiedzi: 63.45%, 100 na 100 punktów. Odpowiedzi są w results/answers.npy.
```

Do 35% dobrych odpowiedzi jest 0 punktów, od 60% jest 100, a między nimi punkty rosną równo. Te same odpowiedzi policzone w numpy też dają 63,45%.

Ustawienia, np. rozmiar plam i liczba odmian obrazu, były dobierane na zbiorze treningowym, ale przy znanych już wynikach na walidacyjnym. Na nowych danych wynik może więc być trochę niższy. Zbioru testowego organizatorzy nie udostępniają.

Zadanie daje 3 minuty bez karty graficznej. Na Apple M3 Ultra trwa to około 18 s, a na jednym rdzeniu około 25 s. Prawie cały ten czas zajmuje uczenie sieci, które działa na jednym rdzeniu.

Program zamienia piksele na rozmyte plamy, uczy na nich własną sieć i łączy jej odpowiedzi z odpowiedziami gotowej. Jak to działa, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: dane i punkty.
- [src/digits.sowa](src/digits.sowa): rysowanie plam, odmiany obrazów do nauki i zgadywanie cyfry.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych danych.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), z której są sieci, ich uczenie i czytanie plików `.npz` i `.pth`. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) jest mniejsze zadanie: 60 obrazów do nauki, 60 do sprawdzenia i mała gotowa sieć. Cyfry są narysowane dla tego repozytorium, a nie wzięte z zadania, więc program działa od razu po sklonowaniu.

```
$ sowa run --release hidden_digits -- sample
Dobre odpowiedzi: 53.33%, 73 na 100 punktów. Odpowiedzi są w results/answers.npy.
```

Danych z zadania nie ma w repozytorium. Trzy pliki, `train.npz`, `val.npz` i `mnist_classifier.pth`, leżą w katalogu `data` [zadania](https://github.com/OlimpiadaAI/III-OlimpiadaAI/tree/main/3_etap/piksele). Zapisz je w `hidden_digits/data/`.

## Sprawdzenie

```sh
sowa check hidden_digits
sowa test hidden_digits
```

## Licencja

- Kod oraz dane w [sample/](sample/): [MIT](../LICENSE).
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
