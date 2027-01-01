# Metoda

Produkty, które ludzie oglądają i kupują razem, mają podobne osadzenia, a zwykle też podobne kategorie. Program niczego się więc nie uczy. Dla nowego produktu szuka podobnych i korzysta z ich kategorii.

## Podobne produkty

Podobieństwo dwóch osadzeń to cosinus kąta między nimi: 1, gdy wskazują ten sam kierunek, 0, gdy nie mają nic wspólnego. Długość osadzenia się nie liczy.

Dla każdego z 2603 nowych produktów program porównuje osadzenie ze wszystkimi 12 145 znanymi i bierze 20 najbardziej podobnych. Nie ma tu skrótów ani przybliżeń. Robi to `soai.nearest_rows`.

## Waga podobnego produktu

Kategorie bardzo podobnego produktu są lepszą podpowiedzią niż kategorie średnio podobnego. Waga podpowiedzi to `exp(5 · podobieństwo)`, więc produkt o podobieństwie 0,9 liczy się 1,65 raza bardziej niż taki o podobieństwie 0,8.

## Ile kategorii podać

Produkt ma średnio 4,6 kategorii. Za dużo kategorii w odpowiedzi psuje wynik tak samo jak za mało, więc ważne jest, kiedy przestać.

{best_guess} układa kategorie od najczęstszej wśród podpowiedzi. Potem sprawdza odpowiedzi z jedną, dwiema, trzema i tak dalej, aż do 12 kategorii. Dla każdej liczy, jak bardzo zgadza się z podpowiedziami, tym samym wzorem {overlap}, którym zadanie ocenia odpowiedź. Wygrywa ta, która zgadza się najbardziej.

## Czego wynik nie gwarantuje

- {best_guess} sprawdza tylko początki listy ułożonej od najczęstszej kategorii. Czasem lepszy byłby inny zestaw, np. pierwsza i trzecia.
- Kategorii, której nie ma żaden z 20 podobnych produktów, program nigdy nie poda.
