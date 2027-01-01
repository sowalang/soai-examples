# Metoda

Obraz to 10 kół po 7 liczb, czyli 70 niewiadomych. Program nie poprawia ich wszystkich naraz. Szuka jednego koła, a pozostałe w tym czasie stoją w miejscu. Robi to {find_circles}.

## Kolor i krycie liczą się od razu

Gdy środek i promień nowego koła są ustalone, najlepszy kolor i krycie wynikają ze wzoru. Dla każdego piksela w kole znane są trzy rzeczy:

- **pod**: co jest pod nowym kołem,
- **przepuszcza**: jaka część światła przechodzi przez koła nad nim,
- **brakuje**: różnica między obrazem i tym, co widać bez nowego koła.

Nowe koło zmienia piksel o `przepuszcza · krycie · (kolor − pod)`. Gdy za niewiadome przyjąć krycie i iloczyny `krycie · kolor`, suma kwadratów błędów jest ich funkcją kwadratową i ma jedno minimum. Kolor albo krycie spoza dozwolonego zakresu program przycina. Wtedy wynik jest już tylko przybliżony.

Do tego wzoru wystarczy dziewięć sum po pikselach koła.

## Sumy nie zależą od wielkości koła

Dla każdego wiersza program raz zapisuje sumy od lewego brzegu do każdej kolumny. Koło to w każdym wierszu jeden odcinek, więc suma z odcinka to różnica dwóch zapisanych liczb. Sprawdzenie jednego miejsca kosztuje tyle, ile koło ma wierszy, a nie pikseli.

Te sumy traktują brzeg koła jako ostry. W zadaniu brzeg jest lekko rozmyty, więc błąd całego obrazu liczy zawsze {draw}, według wzoru z zadania.

## Szukanie miejsca

1. Środki co 3 piksele na całym obrazie i promienie 5, 8, 11, 14 i 17.
2. Od najlepszego z nich przesunięcia o 1, potem o 0,5, 0,25 i 0,125 piksela: w cztery strony oraz na większy i mniejszy promień, dopóki błąd maleje.

Koła się zasłaniają, więc ważna jest też kolejność. Program sprawdza nowe koło na każdym poziomie: pod wszystkimi, między nimi i na wierzchu.

Gęstsza siatka nie pomaga. Przy kroku 2 zamiast 3 błąd na zbiorze walidacyjnym wyniósł 0,00113 zamiast 0,00102, a obliczeń było dwa razy więcej.

## Poprawianie

Pierwsze koła powstają, gdy na kartce nie ma jeszcze następnych, więc często stoją w złym miejscu. Program wyjmuje więc po kolei każde koło i wstawia je od nowa, tam gdzie teraz jest najlepiej. Kończy, gdy przy żadnym z dziesięciu kół błąd już nie maleje.

## Czego wynik nie gwarantuje

- Koła mogą być inne niż te, z których powstał obraz. Koło całkiem zasłonięte nie zostawia śladu, a punkty są tylko za podobieństwo obrazu.
- To nie musi być najlepszy możliwy wynik. Czasem trzeba by przestawić dwa koła naraz, a program przestawia jedno.

## Zakresy

Treść zadania nie podaje, jak duże są koła. W danych treningowych promień ma od 5,01 do 16,94, a krycie od 0,50 do 1. Stąd zakresy w {find_circles}: promień od 5 do 17 i krycie od 0,5 do 1.
