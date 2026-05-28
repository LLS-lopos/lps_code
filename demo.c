#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int liste_taille(void* ptr) {
    if (!ptr) return 0;
    int* meta = (int*)((char*)ptr - sizeof(int));
    return meta[0];
}

void liste_ajoute(void** ptr, void* val) {
    if (!ptr || !val) return;
    int taille = liste_taille(*ptr);
    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;
    int new_capa = capa == 0 ? 4 : capa * 2;
    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(void*));
    if (!new_meta) return;
    new_meta[0] = taille + 1;
    new_meta[taille + 1] = (int)(size_t)val;
    *ptr = (char*)new_meta + sizeof(int);
}

void liste_supprime(void* ptr, int idx) {
    if (!ptr) return;
    int taille = liste_taille(ptr);
    if (idx < 0 || idx >= taille) return;
    int* meta = (int*)((char*)ptr - sizeof(int));
    for (int i = idx; i < taille - 1; i++) {
        ((void**)ptr)[i] = ((void**)ptr)[i + 1];
    }
    meta[0]--;
}

void* liste_get(void* ptr, int idx) {
    if (!ptr) return NULL;
    int taille = liste_taille(ptr);
    if (idx < 0 || idx >= taille) return NULL;
    return ((void**)ptr)[idx];
}

void liste_ajoute_int(void** ptr, int val) {
    if (!ptr) return;
    int taille = liste_taille(*ptr);
    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;
    int new_capa = capa == 0 ? 4 : capa * 2;
    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(int));
    if (!new_meta) return;
    new_meta[0] = taille + 1;
    ((int*)((char*)new_meta + sizeof(int)))[taille] = val;
    *ptr = (char*)new_meta + sizeof(int);
}

int liste_get_int(void* ptr, int idx) {
    if (!ptr) return 0;
    int taille = liste_taille(ptr);
    if (idx < 0 || idx >= taille) return 0;
    return ((int*)ptr)[idx];
}

void liste_ajoute_double(void** ptr, double val) {
    if (!ptr) return;
    int taille = liste_taille(*ptr);
    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;
    int new_capa = capa == 0 ? 4 : capa * 2;
    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(double));
    if (!new_meta) return;
    new_meta[0] = taille + 1;
    ((double*)((char*)new_meta + sizeof(int)))[taille] = val;
    *ptr = (char*)new_meta + sizeof(int);
}

double liste_get_double(void* ptr, int idx) {
    if (!ptr) return 0;
    int taille = liste_taille(ptr);
    if (idx < 0 || idx >= taille) return 0;
    return ((double*)ptr)[idx];
}

void liste_ajoute_char_ptr(void** ptr, char* val) {
    if (!ptr) return;
    int taille = liste_taille(*ptr);
    int capa = taille > 0 ? *(int*)((char*)(*ptr) - sizeof(int)) : 0;
    int new_capa = capa == 0 ? 4 : capa * 2;
    int* new_meta = (int*)realloc(taille > 0 ? (char*)(*ptr) - sizeof(int) : NULL, sizeof(int) + new_capa * sizeof(char*));
    if (!new_meta) return;
    new_meta[0] = taille + 1;
    ((char**)((char*)new_meta + sizeof(int)))[taille] = val;
    *ptr = (char*)new_meta + sizeof(int);
}

char* liste_get_char_ptr(void* ptr, int idx) {
    if (!ptr) return NULL;
    int taille = liste_taille(ptr);
    if (idx < 0 || idx >= taille) return NULL;
    return ((char**)ptr)[idx];
}

typedef struct Compteur {
    int valeur;
} Compteur;

int Compteur_incrementer(Compteur* soi);
int Compteur_decrementer(Compteur* soi);

void main();
int fibonacci(int n);
int est_premier(int n);

int Compteur_incrementer(Compteur* soi) {
    ((*soi)).valeur = (((*soi)).valeur + 1);
    return ((*soi)).valeur;
}

int Compteur_decrementer(Compteur* soi) {
    ((*soi)).valeur = (((*soi)).valeur - 1);
    return ((*soi)).valeur;
}

void main() {
    Compteur c = (Compteur){ .valeur = 0 };
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    Compteur_incrementer(&c);
    printf("%d\n", (c).valeur);
    Compteur_decrementer(&c);
    printf("%d\n", (c).valeur);
    printf("%d\n", fibonacci(10));
    for (int i = 1; i < 21; i += 1) {
        if (est_premier(i)) {
            printf("%d\n", i);
        }
    }
    printf("%s\n", "Compter de 5 a 10:");
    for (int i = 5; i < 11; i += 1) {
        printf("%d\n", i);
    }
    printf("%s\n", "Pairs de 0 a 10:");
    for (int i = 0; i < 11; i += 2) {
        printf("%d\n", i);
    }
    printf("%s\n", "Iterer sur liste:");
    int* ma_liste = ((void*)malloc(4 * sizeof(void*)));
    liste_ajoute_int((void**)&ma_liste, (int)1);
    liste_ajoute_int((void**)&ma_liste, (int)2);
    liste_ajoute_int((void**)&ma_liste, (int)3);
    for (int _idx_elem = 0; _idx_elem < liste_taille(ma_liste); _idx_elem++) {
        int elem = (int)liste_get(ma_liste, _idx_elem);
        printf("%d\n", elem);
    }
    char choix[256];
    printf("%s\n", "Que Faire ?: ");
    fgets(choix, 256, stdin);
    choix[strcspn(choix, "\n")] = 0;
    printf("%s\n", choix);
    double nombre;
    printf("%s\n", "Entrez un nombre: ");
    scanf("%lf", &nombre);
    printf("%lf\n", nombre);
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
    for (int i = 2; i < n; i += 1) {
        if (((i * i) > n)) {
            return 1;
        }
        if (((n % i) == 0)) {
            return 0;
        }
    }
    return 1;
}

