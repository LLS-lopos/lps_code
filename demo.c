#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct Compteur {
    int valeur;
} Compteur;

int Compteur_incrementer(Compteur* soi) {
    (*soi).valeur = ((*soi).valeur + 1);
    return (*soi).valeur;
}

int Compteur_decrementer(Compteur* soi) {
    (*soi).valeur = ((*soi).valeur - 1);
    return (*soi).valeur;
}

int fibonacci(int n) {
    if ((n <= 0)) {
        return 0;
    }
    if ((n == 1)) {
        return 1;
    }
    return (fibonacci((n - 1)) + fibonacci((n - 2)));
}

int est_premier(int n) {
    if ((n < 2)) {
        return 0;
    }
    for (int i = 2; ((i * i) <= n); i = (i + 1)) {
        if (((n % i) == 0)) {
            return 0;
        }
    }
    return 1;
}

void main() {
    Compteur c = (Compteur){ .valeur = 0 };
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    printf("%d\n", c.valeur);
    Compteur_decrementer(&c);
    printf("%d\n", c.valeur);
    printf("%d\n", fibonacci(10));
    for (int i = 1; (i <= 20); i = (i + 1)) {
        if (est_premier(i)) {
            printf("%d\n", i);
        }
    }
    int choix;
    printf("%s\n", "Que Faire ?: ");
    scanf("%d", &choix);
    printf("%d\n", choix);
    int nombre;
    printf("%s\n", "Entrez un nombre: ");
    scanf("%d", &nombre);
    printf("%d\n", nombre);
}

