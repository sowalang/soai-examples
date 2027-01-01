# Metoda

Zadanie pozwala opisać sygnał czterema liczbami i dać je lasowi, który ma najwyżej 10 drzew, a w każdym najwyżej 10 pytań po drodze. O wyniku decydują więc głównie te cztery liczby. Liczy je {features}.

## Najpierw załamek R

Najwyższy punkt sygnału to załamek R, czyli skurcz komór. Jest dużo większy od reszty i w każdym sygnale wygląda podobnie, więc nic nie mówi o zaburzeniu. Program go znajduje i mierzy tylko to, co jest przed nim i za nim.

## Cztery liczby

- **trembling**: typowa zmiana nachylenia co 4 próbki. W migotaniu przedsionków linia cały czas szybko drży. Program bierze medianę, więc pojedyncza fala prawie jej nie zmienia.
- **bump**: jak wysoko najwyższy garb wystaje ponad środek odcinka, który łączy punkty 12 próbek przed nim i 12 za nim. Przedwczesne pobudzenie przedsionków daje dodatkowy garb.
- **dip**: to samo dla dołka. Przedwczesny skurcz komór zostawia głęboki dołek.
- **drop**: największy nagły spadek po załamku R, czyli różnica średnich z trzech próbek i z trzech następnych. Uniesiony odcinek ST kończy się takim progiem.

Przed szukaniem garbu i dołka program wygładza sygnał średnią z 5 próbek, żeby nie mierzyć szumu.

## Las

Drzewo zadaje pytania w rodzaju „czy dip jest większy niż 0,4” i na końcu podaje klasę. Każde z 10 drzew uczy się na trochę innych sygnałach i przy każdym pytaniu wybiera z innych cech, a o odpowiedzi decyduje większość. Robi to `soai.grow_forest`.

Wynik zależy od losowania, ale mało. Dla ziaren od 1 do 8 zrównoważona dokładność wynosi od 0,982 do 0,986.

## Czego wynik nie gwarantuje

- Dane są syntetyczne. Prawdziwe EKG ma 12 odprowadzeń, zakłócenia i wiele uderzeń, a zaburzenia rzadko wyglądają tak wyraźnie.
- Odległości w kodzie, np. 12 próbek, pasują do sygnałów po 150 liczb z tego zadania. Dla innego zapisu trzeba by je zmienić.
