# Metoda

Filtr to 81 wag (9 × 9). Nowa jasność piksela to suma jasności jego i sąsiadów pomnożonych przez wagi. Błąd to średni kwadrat różnicy między wynikiem a oryginałem.

## Układ równań zamiast uczenia krok po kroku

Taki błąd jest funkcją kwadratową wag, więc ma jedno minimum i da się je policzyć od razu. Pochodna błędu po każdej wadze ma być zerem, a to daje 81 równań z 81 niewiadomymi:

- Niech „okno i” to cały obraz przesunięty tak, jak i-ta waga leży względem środka filtra.
- Liczba przy wadze j w równaniu i to suma iloczynów okna i z oknem j.
- Prawa strona równania i to suma iloczynów okna i z oryginałem.

Sumy z wielu obrazów i kolorów wystarczy dodać, a potem raz rozwiązać układ. Robi to {fit_kernel}. Wynik jest najlepszym filtrem 9 × 9 dla obrazów uczących, więc nie ma tu liczby kroków, ich wielkości ani losowania.

Jeśli obrazy nie wyznaczają filtra jednoznacznie, np. wszystkie są jednolite, wynikiem jest błąd, a nie przypadkowy filtr.

## Szybkość

Zwykłe liczenie mnoży każde z 81 okien przez każde inne, czyli ponad 3000 par na kolor. Wiele z tych par leży jednak względem siebie tak samo, a wtedy ich sumy różnią się tylko liczbami z brzegu. Biblioteka `matrix` liczy więc sumę raz dla każdego takiego ułożenia, a pozostałe dostaje przez dodanie i odjęcie brzegów.

Obrazy są od siebie niezależne, więc każdy liczy osobny wątek.

## Dokładność

Jasność zostaje w skali od 0 do 255. Iloczyny i ich sumy są wtedy liczbami całkowitymi i mieszczą się w `Float` bez zaokrąglenia. Zaokrągla dopiero rozwiązywanie układu. Skala od 0 do 1, której używa zadanie, pojawia się tylko w {average_error}.

## Powiększanie w części 2

{enlarge} powiększa obraz dwa razy metodą dwuliniową i zaokrągla jasność do całych. Zaokrąglenie ma dwa skutki:

- Układ równań jest stabilniejszy. W powiększonym obrazie nowe piksele to średnie sąsiednich, więc bez zaokrąglenia okna są od siebie prawie zależne.
- Błąd rośnie z 0,03485 do 0,03515. Punktów jest tyle samo.

Filtr dla części 2 powstaje osobno, na powiększonych obrazach. Oprócz uszkodzenia wyrównuje więc też rozmycie po powiększeniu.

## Wybór wielkości

Zadanie pozwala na filtr do 10 × 10. {KernelSize} dopuszcza tylko nieparzyste boki, bo wtedy filtr ma środek. Program używa największego, 9 × 9.
