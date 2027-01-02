# soai-examples

Programy w języku [Sowa](https://github.com/sowalang/sowa), które używają biblioteki do AI [soai](https://github.com/sowalang/soai). Każdy katalog to osobny program z własnym README.

- [image_filters/](image_filters/): zadanie z III Olimpiady Sztucznej Inteligencji: dwa filtry, które naprawiają uszkodzone obrazy.
- [circle_painter/](circle_painter/): zadanie z III Olimpiady Sztucznej Inteligencji: program odtwarza 10 półprzezroczystych kół, z których powstał obraz.
- [hidden_categories/](hidden_categories/): zadanie z III Olimpiady Sztucznej Inteligencji: program dopisuje produktom sklepu kategorie na podstawie podobnych produktów.
- [hidden_digits/](hidden_digits/): zadanie z III Olimpiady Sztucznej Inteligencji: program zgaduje odręczną cyfrę, z której widać tylko 10 pikseli.
- [ecg_disorders/](ecg_disorders/): zadanie z II Olimpiady Sztucznej Inteligencji: las losowy rozpoznaje zaburzenia serca w sygnale EKG.
- [network_pruning/](network_pruning/): zadanie z I Olimpiady Sztucznej Inteligencji: sieć neuronowa, w której 99,79% wag to zera.
- [mini_gpt/](mini_gpt/): ćwiczenie z kursu Olimpiady Sztucznej Inteligencji: mały GPT, który uczy się na „Panu Tadeuszu” i pisze dalszy ciąg.
- [mini_gpt_gpu/](mini_gpt_gpu/): ten sam GPT, tylko prawie 6 razy większy i uczony na karcie graficznej komputera Apple. Na „Panu Tadeuszu” uczy się w 6 minut i pisze sensowniej. Liczy to biblioteka w Ruście z katalogu [soai_gpu/](soai_gpu/).

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md). Polecenia uruchamia się w głównym katalogu repozytorium, a nazwa programu stoi na końcu:

```sh
sowa check image_filters
sowa test image_filters
```

W katalogu programu są też:

- `sample/`: mała próbka danych, żeby program działał od razu po sklonowaniu,
- `assets/`: obrazki do README,
- `data/`: wszystkie dane. Nie ma ich w repozytorium, a skąd je wziąć, mówi README programu.

## Nowy przykład

Zrób katalog z projektem w Sowie, dodaj bibliotekę i dopisz program do listy wyżej:

```sh
sowa add https://github.com/sowalang/soai nowy_przyklad
```

Jak opisać PR, mówi [Opis PR w Sowie](https://github.com/sowalang/sowa/blob/main/docs/pull-requests.md).

Każdy PR i każdy commit w `main` sprawdza [CI](.github/workflows/sowa.yml) na macOS z Apple Silicon: `sowa check` i `sowa test` we wszystkich katalogach z `sowa.toml`, a w PR także `sowa check --ci`. Raport `sowa review` wstawia jako komentarz w PR. Nowy przykład nie wymaga zmian w CI.

## Licencja

Kod jest na licencji [MIT](LICENSE). Zadania i dane mają własne licencje, podane w README każdego programu.
