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

void main();
int test(int val1, int val2);
int compteur(int val);

void main() {
    int x = 4;
    int a = 2;
    int b = 5;
    printf("%d\n", test(a, b));
    int compte = 0;
    while ((compte < 100)) {
        compte = compteur(compte);
        printf("%d\n", compte);
    }
    printf("%s\n", "gg");
}

int test(int val1, int val2) {
    return (val1 + val2);
}

int compteur(int val) {
    return (val + 1);
}

