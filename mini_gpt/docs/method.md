# Jak program uczy się pisać

Model robi jedną rzecz: patrzy na kilkadziesiąt ostatnich znaków i dla każdego znaku podaje szansę, że będzie następny. Po „Litw” duże szanse powinno mieć „o”. Pisanie to powtarzanie tego w kółko: program losuje znak według tych szans, dopisuje go do tekstu i pyta o następny. Tak samo piszą duże modele, tylko mają dużo więcej wag, czyli liczb, których się uczą: tutaj jest ich 824 158, a w GPT-3 było 175 miliardów.

## Tekst jako numery

Program wypisuje wszystkie różne znaki z tekstu i numeruje je od 0. W całym „Panu Tadeuszu” jest ich 94, razem ze spacją i nowym wierszem. Modele takie jak GPT numerują całe kawałki słów, bo wtedy szybciej się uczą, ale potrzebują listy tych kawałków.

Ostatnią dziesiątą część tekstu program odkłada i się na niej nie uczy. Widać na niej, czy model nauczył się języka, czy tylko zapamiętał tekst.

## Co jest w modelu

1. Każdy znak dostaje opis ze 128 liczb: program dodaje do siebie opis samego znaku i opis miejsca, na którym stoi.
2. Każde miejsce w tekście sprawdza, które wcześniejsze znaki są dla niego ważne, i dodaje do swojego opisu to, co z nich wynika. Robi to na 4 sposoby naraz, więc jeden może patrzeć na początek słowa, a inny na rym w poprzednim wierszu. Późniejszych znaków nie widzi, bo przy pisaniu też ich jeszcze nie ma.
3. Mała sieć neuronowa przelicza każdy opis osobno.
4. Kroki 2 i 3 powtarzają się 4 razy, za każdym razem z innymi wagami.
5. Z ostatniego opisu wychodzą 94 liczby, po jednej na znak, które zamieniają się w szanse.

Dla tekstu krótszego niż 100 tysięcy znaków program bierze mniejszy model: 32 ostatnie znaki, 64 liczby w opisie i 2 powtórzenia.

## Nauka

Na początku wagi są losowe i model zgaduje na ślepo. W jednym kroku program:

1. losuje z tekstu 32 kawałki po 64 znaki,
2. w każdym miejscu kawałka sprawdza, jaką szansę model dał znakowi, który naprawdę tam stoi,
3. liczy, w którą stronę zmienić każdą wagę, żeby te szanse urosły,
4. zmienia wszystkie wagi o mały kawałek w tę stronę.

Przy każdym kroku znika losowa dziesiąta część liczb w modelu. Dzięki temu model nie może oprzeć się na jednej z nich i gorzej mu idzie uczenie się tekstu na pamięć.

Błąd, który program wypisuje, to średnia z ln(1 / szansa prawdziwego znaku). Im mniejszy, tym lepiej. Zgadywanie na ślepo spośród 94 znaków daje ln(94), czyli około 4,54, a błąd 1,84, z którym kończy się nauka na „Panu Tadeuszu”, znaczy, że model waha się tak, jakby wybierał spośród 6 znaków.

## Temperatura

Przed losowaniem szanse można wyostrzyć albo spłaszczyć:

- **0,5**: częściej wygrywają najpewniejsze znaki. Tekst jest poprawniejszy, ale częściej się powtarza.
- **1**: szanse takie, jakich nauczył się model.
- **1,5**: rzadkie znaki wychodzą częściej. Tekst jest bardziej różnorodny, ale pełen słów, których nie ma.

## Czego nie umie

- Nie odpowiada na pytania. Dopisuje dalszy ciąg, tak jak w „Panu Tadeuszu”. Do rozmowy trzeba dużo większego modelu i nauki na rozmowach.
- Pamięta tylko 64 ostatnie znaki, czyli mniej więcej półtora wiersza, więc nie trzyma się tematu.
- Nie zna znaków, których nie było w tekście do nauki. Program mówi wtedy, którego znaku brakuje.
