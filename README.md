# soai-examples

Programy w języku [Sowa](https://github.com/sowalang/sowa), które używają biblioteki do AI [soai](https://github.com/sowalang/soai). Każdy katalog to osobny program z własnym README.

- [image_filters/](image_filters/): zadanie z III Olimpiady Sztucznej Inteligencji: dwa filtry, które naprawiają uszkodzone obrazy.

## Uruchomienie

Potrzebny jest [kompilator Sowy](https://github.com/sowalang/sowa/blob/main/compiler/README.md). Polecenia uruchamia się w głównym katalogu repozytorium, a nazwa programu stoi na końcu:

```sh
sowa check image_filters
sowa test image_filters
```

Dane do przykładów nie są w repozytorium. Skąd je wziąć, mówi README każdego programu.

## Nowy przykład

Zrób katalog z projektem w Sowie, dodaj bibliotekę i dopisz program do listy wyżej:

```sh
sowa add https://github.com/sowalang/soai nowy_przyklad
```

Jak opisać PR, mówi [Opis PR w Sowie](https://github.com/sowalang/sowa/blob/main/docs/pull-requests.md).

## Licencja

Kod jest na licencji [MIT](LICENSE). Zadania i dane mają własne licencje, podane w README każdego programu.
