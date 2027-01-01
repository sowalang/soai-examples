# Metoda

Wynik w zadaniu rośnie z liczbą zer i maleje z błędem, a 1% niezerowych wag kosztuje tyle samo co błąd 10. Błąd sieci, która zawsze podaje średnią, to ponad 30 000. Program szuka więc sieci, która ma jak najmniej wag i jeszcze dobrze zgaduje.

## Najpierw mała sieć

Im więcej neuronów, tym dłużej trwa nauka i tym więcej wag trzeba potem wyzerować. Tym danym wystarcza 16 neuronów zamiast 1024. Na końcu {widen} dokłada brakujące neurony z samymi zerami. Taki neuron nic nie zmienia, bo jego waga do każdego wyjścia też jest zerem.

## Trzy kroki

Program podaje je funkcji {learn_sparse}:

1. Sieć uczy się ze wszystkimi wagami, 30 przejść przez dane.
2. Zostaje 600 najważniejszych wag i sieć uczy się dalej, 10 przejść.
3. Zostaje 300 i sieć uczy się jeszcze 30 przejść.

Waga raz wyzerowana zostaje zerem. Cięcie od razu do 300 też daje komplet punktów, ale na raty błąd jest trochę mniejszy: dla ziaren od 1 do 4 wynosi od 6,9 do 13,5 zamiast od 7,7 do 14,7, przy tej samej liczbie przejść.

## Która waga jest ważna

Duża waga nie zawsze jest ważna. Może stać przy wejściu, które prawie się nie zmienia, albo przy neuronie, od którego wyjścia mało zależą. Dlatego `soai.prune` liczy, jak bardzo każda waga wpływa na wyjścia dla prawdziwych danych, i zostawia te o największym wpływie.

Wyszło z tego też coś o samych danych: sieć korzysta tylko z 10 ze 128 wejść.

## Skala liczb do zgadnięcia

Liczby do zgadnięcia mają odchylenie standardowe około 177, a metoda Adam na początku zmienia każdą wagę o podobny mały krok. Do tak dużych liczb wagi szłyby bardzo długo. Program dzieli więc każdą kolumnę tak, żeby jej liczby były około 10 razy mniejsze od 1, a po nauce mnoży wagi wyjść z powrotem.

## Czego wynik nie gwarantuje

- 300 wag to nie najmniejsza możliwa liczba. Komplet punktów jest od wyniku 0,95, więc program dalej nie szuka.
- Liczby 16, 600 i 300 pasują do tych danych. Dla innych trzeba by je dobrać od nowa.
