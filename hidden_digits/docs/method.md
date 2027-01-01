# Jak program zgaduje cyfrę z 10 pikseli

Z obrazu 28 × 28 zostało 10 pikseli, które leżą na kresce cyfry. Do nauki jest 500 takich obrazów, czyli około 50 na cyfrę, oraz gotowa sieć, która umie rozpoznawać całe cyfry. Sama gotowa sieć radzi sobie źle: na tych obrazach ma 19% dobrych odpowiedzi, a zgadywanie na ślepo daje 10%.

## Z punktów do zarysu

Dziesięć osobnych punktów prawie nigdy nie trafia w te same miejsca co dziesięć punktów z innego obrazu tej samej cyfry. Program zamienia więc każdy punkt na rozmytą plamę: w środku ma ona jasność 1, a 1,6 piksela dalej około 0,61. Jasności plam się dodają, najwyżej do 1. Blisko leżące punkty łączą się w kawałek kreski, a cyfry z punktami obok siebie dają podobne obrazy.

Już to wystarcza, żeby gotowa sieć miała 47% dobrych odpowiedzi.

## Własna sieć i dużo odmian

Program uczy też własną sieć od początku. 500 obrazów to na to za mało, więc z każdego robi 100 odmian:

1. Bierze 10 punktów obrazu i 10 punktów innego, losowego obrazu tej samej cyfry.
2. Z tych 20 losuje 10.
3. Obraca je, rozciąga i pochyla o najwyżej 20%, a potem przesuwa o najwyżej 1 piksel.
4. Rysuje plamy i zmniejsza obraz do 14 × 14.

Sieć ma 196 wejść, 128 neuronów i 10 wyjść. Przechodzi przez 50 000 odmian 6 razy i uczy się, żeby wyjście z numerem cyfry było bliskie 1, a pozostałe bliskie 0.

## Dwa głosy

Własna sieć wie, jak wygląda cyfra z 10 punktów, a gotowa zna kształty całych cyfr. Program dodaje ich odpowiedzi i wybiera cyfrę z największą sumą. Odpowiedzi gotowej sieci najpierw osłabia: mnoży je przez 0,2 i zamienia na prawdopodobieństwa. Bez tego byłaby zbyt pewna siebie i zagłuszałaby własną.

| Kto zgaduje | Dobre odpowiedzi na 2000 obrazach walidacyjnych |
|---|---|
| gotowa sieć, same piksele | 19,25% |
| gotowa sieć, plamy | 47,40% |
| własna sieć | 60,30% |
| obie razem | 63,45% |

## Czego wynik nie gwarantuje

- Komplet punktów jest od 60% dobrych odpowiedzi, a program ma na danych walidacyjnych tylko trochę więcej. Inne 2000 obrazów może z samego przypadku dać wynik o 2 punkty procentowe niższy albo wyższy.
- Najczęściej program myli 7 z 9 i 4 z 9, bo różni je krótki kawałek kreski, na który może nie trafić żaden z 10 punktów.
- Liczby 1,6, 20%, 1 piksel, 100 odmian i 0,2 pasują do tych danych. Dla innych trzeba by je dobrać od nowa.
