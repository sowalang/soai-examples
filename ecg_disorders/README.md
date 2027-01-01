# ecg_disorders

Zadanie [„Wykrywanie Zaburzeń Sygnału EKG”](https://github.com/OlimpiadaAI/II-OlimpiadaAI/tree/main/1_etap/3_wykrywanie_zaburzen_sygnalu_ekg) z II Olimpiady Sztucznej Inteligencji, rozwiązane w całości w języku [Sowa](https://github.com/sowalang/sowa): bez scikit-learn, numpy i kodu w Ruście. Program dostaje jedno uderzenie serca jako 150 liczb i rozpoznaje jedno z czterech zaburzeń albo zdrowe serce. Las losowy uczy się w samej Sowie.

Wynik na zbiorze walidacyjnym z zadania:

```
$ sowa run --release ecg_disorders -- data/train_validation_sets.npz
zdrowe serce: 819 z 819 dobrze
migotanie przedsionków (afib): 142 z 142 dobrze
przedwczesne pobudzenie przedsionków (pac): 185 z 191 dobrze
przedwczesny skurcz komór (pvc): 190 z 197 dobrze
uniesienie odcinka ST (st_elevation): 149 z 151 dobrze
Zrównoważona dokładność: 0.984, 100 na 100 punktów. Odpowiedzi są w results/answers.txt.
```

Zrównoważona dokładność to średnia z pięciu klas: jaką część sygnałów danej klasy program rozpoznał. Komplet punktów jest od 0,98. scikit-learn liczy dla zapisanych odpowiedzi tę samą wartość, 0,98396.

To dane syntetyczne, więc wynik nic nie mówi o prawdziwych badaniach. Do tego cechy były dobierane z patrzeniem na zbiór walidacyjny, więc 0,984 może być trochę zawyżone. Gdy program uczy się na zbiorze walidacyjnym, a odpowiada na treningowym, wychodzi od 0,967 do 0,978 zależnie od ziarna lasu, czyli od 95 do 99 punktów. Zbioru testowego organizatorzy nie udostępniają.

Zadanie daje na to minutę. Na Apple M3 Ultra nauka i odpowiedzi trwają mniej niż 0,1 s, na jednym rdzeniu.

Zadanie pozwala na cztery liczby opisujące sygnał i na las z najwyżej 10 drzew. Jakie to liczby i skąd się wzięły, mówi [method.md](docs/method.md).

- [src/main.sowa](src/main.sowa): specyfikacja programu: dane, klasy i punkty.
- [src/signals.sowa](src/signals.sowa): cztery liczby, po których widać zaburzenie.
- [impl/](impl/): kod.
- [tests/](tests/): dalsze testy, także całego programu na małych plikach.
- [sowa.toml](sowa.toml): `[libraries]` podaje adres, wersję, commit i hash biblioteki [soai](https://github.com/sowalang/soai), z której są las losowy, zrównoważona dokładność i czytanie `.npz`. Ona też jest w Sowie, a jej źródła pobierają się same przy pierwszym uruchomieniu.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md).

W [sample/](sample/) jest plik z 200 sygnałami do nauki i 100 do sprawdzenia, więc program działa od razu po sklonowaniu. Nie pochodzą z zadania: to proste krzywe zrobione dla tego repozytorium, łatwiejsze od danych z zadania.

```
$ sowa run --release ecg_disorders -- sample/signals.npz
zdrowe serce: 45 z 45 dobrze
migotanie przedsionków (afib): 14 z 14 dobrze
przedwczesne pobudzenie przedsionków (pac): 10 z 10 dobrze
przedwczesny skurcz komór (pvc): 18 z 18 dobrze
uniesienie odcinka ST (st_elevation): 13 z 13 dobrze
Zrównoważona dokładność: 1, 100 na 100 punktów. Odpowiedzi są w results/answers.txt.
```

Danych z zadania nie ma w repozytorium. Plik `train_validation_sets.npz` leży w [katalogu zadania](https://github.com/OlimpiadaAI/II-OlimpiadaAI/tree/main/1_etap/3_wykrywanie_zaburzen_sygnalu_ekg). Zapisz go w `ecg_disorders/data/`.

## Sprawdzenie

```sh
sowa check ecg_disorders
sowa test ecg_disorders
```

## Licencja

- Kod oraz dane w [sample/](sample/): [MIT](../LICENSE).
- Treść zadania: [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/). Nie ma jej w tym repozytorium.
