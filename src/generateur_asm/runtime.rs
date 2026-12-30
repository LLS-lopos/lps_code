use super::plateforme::Plateforme;

pub fn emettre_runtime(sortie: &mut String, plateforme: Plateforme) {
    sortie.push_str(".intel_syntax noprefix\n");
    emettre_entree(sortie, plateforme);
    sortie.push_str(
        r#"
rt_alloc:
    mov rax, rdi
    add rax, 15
    and rax, -16
    mov rcx, [rip+heap_current]
    mov rdx, rcx
    add rdx, rax
    mov [rip+heap_current], rdx
    mov rax, rcx
    ret

rt_option_vide:
    mov rdi, 24
    call rt_alloc
    mov qword ptr [rax], 1
    mov qword ptr [rax+8], 0
    mov qword ptr [rax+16], 0
    ret

rt_option_valeur:
    push rbp
    mov rbp, rsp
    sub rsp, 16
    mov [rbp-8], rdi
    mov rdi, 24
    call rt_alloc
    mov qword ptr [rax], 1
    mov qword ptr [rax+8], 1
    mov rdx, [rbp-8]
    mov [rax+16], rdx
    mov rsp, rbp
    pop rbp
    ret

rt_resultat_echec:
    push rbp
    mov rbp, rsp
    sub rsp, 16
    mov [rbp-8], rdi
    mov rdi, 24
    call rt_alloc
    mov qword ptr [rax], 1
    mov qword ptr [rax+8], 0
    mov rdx, [rbp-8]
    mov [rax+16], rdx
    mov rsp, rbp
    pop rbp
    ret

rt_option_retenir:
    test rdi, rdi
    jz .L_option_retenir_fin
    inc qword ptr [rdi]
.L_option_retenir_fin:
    mov rax, rdi
    ret

rt_option_liberer:
    test rdi, rdi
    jz .L_option_liberer_fin
    cmp qword ptr [rdi], 0
    je .L_option_liberer_fin
    dec qword ptr [rdi]
.L_option_liberer_fin:
    ret

rt_option_est_present:
    test rdi, rdi
    jz .L_option_absent
    mov eax, dword ptr [rdi+8]
    ret
.L_option_absent:
    xor eax, eax
    ret

rt_option_lire_entier:
    test rdi, rdi
    jz .L_option_entier_absent
    mov rax, [rdi+16]
    ret
.L_option_entier_absent:
    xor eax, eax
    ret

rt_option_lire_decimal:
    test rdi, rdi
    jz .L_option_decimal_absent
    mov rax, [rdi+16]
    ret
.L_option_decimal_absent:
    xor eax, eax
    ret

rt_option_lire_texte:
    test rdi, rdi
    jz .L_option_texte_absent
    mov rax, [rdi+16]
    ret
.L_option_texte_absent:
    lea rax, [rip+rt_str_empty]
    ret

rt_strlen:
    xor eax, eax
.L_strlen_loop:
    cmp byte ptr [rdi+rax], 0
    je .L_strlen_fin
    inc rax
    jmp .L_strlen_loop
.L_strlen_fin:
    ret

rt_strcmp:
.L_strcmp_loop:
    mov dl, [rdi]
    mov al, [rsi]
    cmp dl, al
    jne .L_strcmp_diff
    test dl, dl
    jz .L_strcmp_egal
    inc rdi
    inc rsi
    jmp .L_strcmp_loop
.L_strcmp_diff:
    movzx eax, dl
    movzx r8d, byte ptr [rsi]
    sub rax, r8
    ret
.L_strcmp_egal:
    xor eax, eax
    ret

rt_strcpy:
.L_strcpy_loop:
    mov dl, [rsi]
    mov [rdi], dl
    inc rdi
    inc rsi
    test dl, dl
    jnz .L_strcpy_loop
    ret

rt_strdup:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    call rt_strlen
    inc rax
    mov rdi, rax
    call rt_alloc
    mov rdi, rax
    mov [rbp-16], rdi
    mov rsi, [rbp-8]
    call rt_strcpy
    mov rax, [rbp-16]
    mov rsp, rbp
    pop rbp
    ret

rt_print_cstr:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    test rdi, rdi
    jnz .L_print_cstr_ok
    lea rdi, [rip+rt_str_null]
.L_print_cstr_ok:
    mov [rbp-8], rdi
    call rt_strlen
    mov rsi, rax
    mov rdi, [rbp-8]
    call rt_write
    lea rdi, [rip+rt_str_nl]
    mov rsi, 1
    call rt_write
    mov rsp, rbp
    pop rbp
    ret

rt_i64_to_cstr:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov rax, rdi
    xor ecx, ecx
    test rax, rax
    jns .L_i64_pos
    neg rax
    mov ecx, 1
.L_i64_pos:
    lea rsi, [rip+rt_num_buf+31]
    mov byte ptr [rsi], 0
.L_i64_digit:
    xor edx, edx
    mov r8, 10
    div r8
    add dl, '0'
    dec rsi
    mov [rsi], dl
    test rax, rax
    jnz .L_i64_digit
    test ecx, ecx
    jz .L_i64_fin
    dec rsi
    mov byte ptr [rsi], '-'
.L_i64_fin:
    mov rdi, rsi
    call rt_strdup
    mov rsp, rbp
    pop rbp
    ret

rt_f64_to_cstr:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 32
    movq xmm0, rdi
    xor ecx, ecx
    mov rax, 0x8000000000000000
    test rdi, rax
    jz .L_f64_pos
    mov ecx, 1
    mov rax, 0x7fffffffffffffff
    and rdi, rax
    movq xmm0, rdi
.L_f64_pos:
    mov eax, 1000000
    cvtsi2sd xmm1, eax
    mulsd xmm0, xmm1
    cvttsd2si r8, xmm0
    mov rax, r8
    xor edx, edx
    mov r9, 1000000
    div r9
    mov [rbp-8], rax
    mov [rbp-16], rdx
    mov [rbp-24], ecx
    lea rsi, [rip+rt_num_buf+31]
    mov byte ptr [rsi], 0
    dec rsi
    mov rcx, [rbp-16]
    mov r9d, 6
.L_f64_frac:
    mov rax, rcx
    xor edx, edx
    mov r8, 10
    div r8
    mov rcx, rax
    add dl, '0'
    mov [rsi], dl
    dec rsi
    dec r9d
    jnz .L_f64_frac
    mov byte ptr [rsi], '.'
    dec rsi
    mov rcx, [rbp-8]
    test rcx, rcx
    jnz .L_f64_int
    mov byte ptr [rsi], '0'
    dec rsi
    jmp .L_f64_int_done
.L_f64_int:
    mov rax, rcx
    xor edx, edx
    mov r8, 10
    div r8
    mov rcx, rax
    add dl, '0'
    mov [rsi], dl
    dec rsi
    test rcx, rcx
    jnz .L_f64_int
.L_f64_int_done:
    cmp dword ptr [rbp-24], 0
    je .L_f64_fin
    mov byte ptr [rsi], '-'
    dec rsi
.L_f64_fin:
    inc rsi
    mov rdi, rsi
    call rt_strdup
    mov rsp, rbp
    pop rbp
    ret

rt_print_i64:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    call rt_i64_to_cstr
    mov rdi, rax
    call rt_print_cstr
    mov rsp, rbp
    pop rbp
    ret

rt_print_f64:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    call rt_f64_to_cstr
    mov rdi, rax
    call rt_print_cstr
    mov rsp, rbp
    pop rbp
    ret

rt_concat_ss:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 32
    mov [rbp-8], rdi
    mov [rbp-16], rsi
    call rt_strlen
    mov [rbp-24], rax
    mov rdi, [rbp-16]
    call rt_strlen
    add rax, [rbp-24]
    add rax, 2
    mov rdi, rax
    call rt_alloc
    mov [rbp-32], rax
    mov rdi, rax
    mov rsi, [rbp-8]
    call rt_strcpy
    mov rdi, [rbp-32]
    add rdi, [rbp-24]
    mov byte ptr [rdi], ' '
    inc rdi
    mov rsi, [rbp-16]
    call rt_strcpy
    mov rax, [rbp-32]
    mov rsp, rbp
    pop rbp
    ret

rt_read_line:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    lea r9, [rsi-1]
    mov [rbp-16], r9
    xor r8, r8
.L_read_loop:
    cmp r8, [rbp-16]
    jge .L_read_fin
    mov rax, [rip+rt_in_pos]
    cmp rax, [rip+rt_in_len]
    jb .L_read_take
    mov rdx, 256
    lea rsi, [rip+rt_stdin_buf]
    xor edi, edi
    call rt_sys_read
    test rax, rax
    jz .L_read_fin
    mov [rip+rt_in_len], rax
    mov qword ptr [rip+rt_in_pos], 0
    jmp .L_read_loop
.L_read_take:
    mov rax, [rip+rt_in_pos]
    inc qword ptr [rip+rt_in_pos]
    lea rcx, [rip+rt_stdin_buf]
    mov dl, [rcx+rax]
    cmp dl, 10
    je .L_read_fin
    mov rcx, [rbp-8]
    mov [rcx+r8], dl
    inc r8
    jmp .L_read_loop
.L_read_fin:
    mov rcx, [rbp-8]
    mov byte ptr [rcx+r8], 0
    mov rax, r8
    mov rsp, rbp
    pop rbp
    ret

rt_memcpy:
    test rdx, rdx
    jz .L_memcpy_fin
.L_memcpy_loop:
    mov cl, [rsi]
    mov [rdi], cl
    inc rdi
    inc rsi
    dec rdx
    jnz .L_memcpy_loop
.L_memcpy_fin:
    ret

rt_realloc:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 32
    mov [rbp-8], rdi
    mov [rbp-16], rsi
    mov [rbp-24], rdx
    mov rdi, rsi
    call rt_alloc
    mov [rbp-32], rax
    mov rdi, rax
    mov rsi, [rbp-8]
    mov rdx, [rbp-24]
    call rt_memcpy
    mov rax, [rbp-32]
    mov rsp, rbp
    pop rbp
    ret

rt_read_line_dyn:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 32
    mov qword ptr [rbp-8], 64
    mov qword ptr [rbp-16], 0
    mov rdi, 64
    call rt_alloc
    mov [rbp-24], rax
.L_rld_loop:
    mov rax, [rip+rt_in_pos]
    cmp rax, [rip+rt_in_len]
    jb .L_rld_take
    mov rdx, 256
    lea rsi, [rip+rt_stdin_buf]
    xor edi, edi
    call rt_sys_read
    test rax, rax
    jz .L_rld_fin
    mov [rip+rt_in_len], rax
    mov qword ptr [rip+rt_in_pos], 0
    jmp .L_rld_loop
.L_rld_take:
    mov rax, [rip+rt_in_pos]
    inc qword ptr [rip+rt_in_pos]
    lea rcx, [rip+rt_stdin_buf]
    mov dl, [rcx+rax]
    cmp dl, 10
    je .L_rld_fin
    mov r8, [rbp-16]
    lea r9, [r8+1]
    cmp r9, [rbp-8]
    jb .L_rld_store
    mov rdi, [rbp-24]
    mov rsi, [rbp-8]
    shl rsi, 1
    mov [rbp-8], rsi
    mov rdx, r8
    call rt_realloc
    mov [rbp-24], rax
.L_rld_store:
    mov rdi, [rbp-24]
    mov [rdi+r8], dl
    mov [rbp-16], r9
    jmp .L_rld_loop
.L_rld_fin:
    mov rdi, [rbp-24]
    mov r8, [rbp-16]
    mov byte ptr [rdi+r8], 0
    mov rax, rdi
    mov rsp, rbp
    pop rbp
    ret

rt_parse_i64:
    xor rax, rax
    xor ecx, ecx
    mov dl, [rdi]
    cmp dl, '-'
    jne .L_parse_i_loop
    mov ecx, 1
    inc rdi
.L_parse_i_loop:
    mov dl, [rdi]
    test dl, dl
    jz .L_parse_i_fin
    cmp dl, '0'
    jb .L_parse_i_fin
    cmp dl, '9'
    ja .L_parse_i_fin
    imul rax, rax, 10
    movzx edx, dl
    sub edx, '0'
    add rax, rdx
    inc rdi
    jmp .L_parse_i_loop
.L_parse_i_fin:
    test ecx, ecx
    jz .L_parse_i_ret
    neg rax
.L_parse_i_ret:
    ret

rt_parse_f64:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    xor r8, r8
    xor r9, r9
    xor ecx, ecx
    mov dl, [rdi]
    cmp dl, '-'
    jne .L_parse_f_int
    mov ecx, 1
    inc rdi
.L_parse_f_int:
    mov dl, [rdi]
    cmp dl, '0'
    jb .L_parse_f_after_int
    cmp dl, '9'
    ja .L_parse_f_after_int
    imul r8, r8, 10
    movzx eax, dl
    sub eax, '0'
    add r8, rax
    inc rdi
    jmp .L_parse_f_int
.L_parse_f_after_int:
    cmp dl, '.'
    jne .L_parse_f_fin
    inc rdi
.L_parse_f_frac:
    mov dl, [rdi]
    cmp dl, '0'
    jb .L_parse_f_fin
    cmp dl, '9'
    ja .L_parse_f_fin
    imul r8, r8, 10
    movzx eax, dl
    sub eax, '0'
    add r8, rax
    inc r9
    inc rdi
    jmp .L_parse_f_frac
.L_parse_f_fin:
    cvtsi2sd xmm0, r8
    cmp r9, 15
    ja .L_parse_f_clamp
    lea rax, [rip+rt_pow10]
    movsd xmm1, [rax+r9*8]
    divsd xmm0, xmm1
.L_parse_f_clamp:
    test ecx, ecx
    jz .L_parse_f_ret
    mov rax, 0x8000000000000000
    movq xmm1, rax
    xorpd xmm0, xmm1
.L_parse_f_ret:
    movq rax, xmm0
    mov rsp, rbp
    pop rbp
    ret

rt_liste_creer:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov rdi, 24
    call rt_alloc
    mov [rbp-8], rax
    mov qword ptr [rax], 0
    mov qword ptr [rax+8], 4
    mov rdi, 32
    call rt_alloc
    mov rdx, [rbp-8]
    mov [rdx+16], rax
    mov rax, rdx
    mov rsp, rbp
    pop rbp
    ret

rt_liste_taille:
    mov rax, [rdi]
    ret

rt_liste_get:
    mov rax, [rdi+16]
    mov rax, [rax+rsi*8]
    ret

rt_liste_get_i64:
    mov rax, [rdi+16]
    mov rax, [rax+rsi*8]
    ret

rt_liste_get_f64:
    mov rax, [rdi+16]
    mov rax, [rax+rsi*8]
    ret

rt_liste_get_str:
    mov rax, [rdi+16]
    mov rax, [rax+rsi*8]
    ret

rt_liste_ajoute:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    mov [rbp-16], rsi
    mov rdx, [rdi]
    mov rcx, [rdi+8]
    cmp rdx, rcx
    jl .L_liste_add_store
    shl rcx, 1
    test rcx, rcx
    jnz .L_liste_add_alloc
    mov rcx, 4
.L_liste_add_alloc:
    mov r8, [rdi]
    mov [rdi+8], rcx
    mov rsi, [rdi+16]
    mov rdi, rcx
    shl rdi, 3
    call rt_alloc
    mov r9, [rbp-8]
    mov [r9+16], rax
    xor rcx, rcx
.L_liste_add_copy:
    cmp rcx, r8
    jge .L_liste_add_store
    mov r10, [rsi+rcx*8]
    mov [rax+rcx*8], r10
    inc rcx
    jmp .L_liste_add_copy
.L_liste_add_store:
    mov rdi, [rbp-8]
    mov rax, [rdi+16]
    mov rcx, [rdi]
    mov rsi, [rbp-16]
    mov [rax+rcx*8], rsi
    inc qword ptr [rdi]
    mov rsp, rbp
    pop rbp
    ret

rt_liste_supprime:
    mov rdx, [rdi]
    test rsi, rsi
    js .L_liste_sup_fin
    cmp rsi, rdx
    jge .L_liste_sup_fin
    mov rax, [rdi+16]
.L_liste_sup_loop:
    lea rcx, [rdx-1]
    cmp rsi, rcx
    jge .L_liste_sup_done
    mov r8, [rax+rsi*8+8]
    mov [rax+rsi*8], r8
    inc rsi
    jmp .L_liste_sup_loop
.L_liste_sup_done:
    dec qword ptr [rdi]
.L_liste_sup_fin:
    ret

rt_dict_creer:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov rdi, 32
    call rt_alloc
    mov [rbp-8], rax
    mov qword ptr [rax], 0
    mov qword ptr [rax+8], 4
    mov rdi, 32
    call rt_alloc
    mov rdx, [rbp-8]
    mov [rdx+16], rax
    mov rdi, 32
    call rt_alloc
    mov rdx, [rbp-8]
    mov [rdx+24], rax
    mov rax, rdx
    mov rsp, rbp
    pop rbp
    ret

rt_dict_set:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 48
    mov [rbp-8], rdi
    mov [rbp-16], rsi
    mov [rbp-24], rdx
    xor ecx, ecx
.L_dict_set_search:
    mov rdi, [rbp-8]
    cmp rcx, [rdi]
    jge .L_dict_set_append
    mov rax, [rdi+16]
    mov rdi, [rax+rcx*8]
    mov rsi, [rbp-16]
    call rt_strcmp
    test rax, rax
    jz .L_dict_set_store
    inc rcx
    jmp .L_dict_set_search
.L_dict_set_append:
    mov rdi, [rbp-8]
    mov rcx, [rdi]
    mov rax, [rdi+8]
    cmp rcx, rax
    jl .L_dict_set_store
    shl rax, 1
    test rax, rax
    jnz .L_dict_set_cap
    mov rax, 4
.L_dict_set_cap:
    mov rdx, [rbp-8]
    mov [rdx+8], rax
    mov rdi, rax
    shl rdi, 3
    call rt_alloc
    mov [rbp-40], rax
    mov rdi, [rbp-8]
    mov rax, [rdi+8]
    shl rax, 3
    mov [rbp-32], rax
    mov rdi, rax
    call rt_alloc
    mov [rbp-48], rax
    mov rdi, [rbp-8]
    mov rcx, [rdi]
    mov [rbp-32], rcx
    mov rsi, [rdi+16]
    mov rdx, [rdi+24]
    mov r8, [rbp-40]
    mov [rdi+16], r8
    mov r8, [rbp-48]
    mov [rdi+24], r8
    mov [rbp-40], rsi
    mov [rbp-48], rdx
    xor rcx, rcx
.L_dict_set_copy:
    cmp rcx, [rbp-32]
    jge .L_dict_set_copied
    mov rax, [rbp-40]
    mov r8, [rax+rcx*8]
    mov rax, [rbp-8]
    mov rsi, [rax+16]
    mov [rsi+rcx*8], r8
    mov rax, [rbp-48]
    mov r8, [rax+rcx*8]
    mov rax, [rbp-8]
    mov rsi, [rax+24]
    mov [rsi+rcx*8], r8
    inc rcx
    jmp .L_dict_set_copy
.L_dict_set_copied:
    mov rdi, [rbp-8]
    mov rcx, [rdi]
.L_dict_set_store:
    mov rdi, [rbp-8]
    mov rax, [rdi+16]
    mov rsi, [rbp-16]
    mov [rax+rcx*8], rsi
    mov rax, [rdi+24]
    mov rdx, [rbp-24]
    mov [rax+rcx*8], rdx
    cmp rcx, [rdi]
    jl .L_dict_set_ret
    inc qword ptr [rdi]
.L_dict_set_ret:
    mov rsp, rbp
    pop rbp
    ret

rt_dict_get:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    mov [rbp-16], rsi
    xor ecx, ecx
.L_dict_get_loop:
    mov rdx, [rbp-8]
    cmp rcx, [rdx]
    jge .L_dict_get_absent
    mov rax, [rdx+16]
    mov rdi, [rax+rcx*8]
    mov rsi, [rbp-16]
    call rt_strcmp
    test rax, rax
    jz .L_dict_get_trouve
    inc rcx
    jmp .L_dict_get_loop
.L_dict_get_trouve:
    mov rdx, [rbp-8]
    mov rax, [rdx+24]
    mov rax, [rax+rcx*8]
    jmp .L_dict_get_ret
.L_dict_get_absent:
    xor eax, eax
.L_dict_get_ret:
    mov rsp, rbp
    pop rbp
    ret

rt_dict_valeurs:
    push rbp
    mov rbp, rsp
    and rsp, -16
    sub rsp, 16
    mov [rbp-8], rdi
    call rt_liste_creer
    mov [rbp-16], rax
    xor ecx, ecx
.L_dict_val_loop:
    mov rdx, [rbp-8]
    cmp rcx, [rdx]
    jge .L_dict_val_ret
    mov rdi, [rbp-16]
    mov rax, [rdx+24]
    mov rsi, [rax+rcx*8]
    call rt_liste_ajoute
    inc rcx
    jmp .L_dict_val_loop
.L_dict_val_ret:
    mov rax, [rbp-16]
    mov rsp, rbp
    pop rbp
    ret

"#,
    );
    emettre_sys(sortie, plateforme);
}

/// Point d'entree : le runtime Lopos ne retourne jamais (ExitProcess / _exit /
/// syscall exit), donc aucun registre non volatil de l'ABI hote n'a a etre restaure.
fn emettre_entree(sortie: &mut String, plateforme: Plateforme) {
    sortie.push_str(&format!(".globl {}\n\n{}:\n", plateforme.entree(), plateforme.entree()));
    sortie.push_str(
        "    and rsp, -16\n\
         \x20   lea r12, [rip+eval_stack_top]\n\
         \x20   lea rax, [rip+heap_start]\n\
         \x20   mov [rip+heap_current], rax\n",
    );
    match plateforme {
        Plateforme::Linux => sortie.push_str(
            "    mov rdi, [rsp]\n\
             \x20   lea rsi, [rsp+8]\n",
        ),
        Plateforme::Windows => sortie.push_str(
            "    mov edi, ecx\n\
             \x20   mov rsi, rdx\n",
        ),
        Plateforme::Macos => {}
    }
    sortie.push_str("    call principal\n");
    match plateforme {
        Plateforme::Linux => sortie.push_str("    mov rdi, rax\n    mov eax, 60\n    syscall\n\n"),
        Plateforme::Macos => sortie.push_str("    mov rdi, rax\n    call _exit\n\n"),
        Plateforme::Windows => {
            sortie.push_str("    mov ecx, eax\n    call qword ptr [rip+__imp_ExitProcess]\n\n")
        }
    }
}

/// Couche systeme : entree/sortie et terminaison pour chaque OS.
/// Les fonctions internes `rt_write` et `rt_sys_read` gardent la convention
/// interne Lopos (rdi, rsi, rdx ; resultat dans rax).
fn emettre_sys(sortie: &mut String, plateforme: Plateforme) {
    match plateforme {
        Plateforme::Linux => {
            sortie.push_str(
                "rt_write:\n\
                 \x20   mov rdx, rsi\n\
                 \x20   mov rsi, rdi\n\
                 \x20   mov edi, 1\n\
                 \x20   mov eax, 1\n\
                 \x20   syscall\n\
                 \x20   ret\n\n\
                 rt_sys_read:\n\
                 \x20   mov eax, 0\n\
                 \x20   syscall\n\
                 \x20   ret\n\n",
            );
        }
        Plateforme::Macos => {
            // libSystem (SysV AMD64) : adapter la convention interne
            // (pointeur, longueur) vers write(fd, pointeur, longueur).
            sortie.push_str(
                "rt_write:\n\
                 \x20   mov rdx, rsi\n\
                 \x20   mov rsi, rdi\n\
                 \x20   mov edi, 1\n\
                 \x20   jmp _write\n\n\
                 rt_sys_read:\n    jmp _read\n\n",
            );
        }
        Plateforme::Windows => {
            // Win64 ABI : rcx, rdx, r8, r9 + 32 octets d'ombre, rdi/rsi non volatils.
            // Trame de 72 octets (rsp%16==0 avant chaque call) :
            // [rsp+0..31] ombre, [rsp+32] 5e argument, [rsp+40] nb d'octets,
            // [rsp+48] rdi sauvegarde, [rsp+56] rsi sauvegarde, [rsp+64] rdx sauvegarde.
            sortie.push_str(
                "rt_write:\n\
                 \x20   sub rsp, 72\n\
                 \x20   mov [rsp+48], rdi\n\
                 \x20   mov [rsp+56], rsi\n\
                 \x20   mov [rsp+64], rdx\n\
                 \x20   mov ecx, -11\n\
                 \x20   call qword ptr [rip+__imp_GetStdHandle]\n\
                 \x20   mov rcx, rax\n\
                 \x20   mov rdx, [rsp+48]\n\
                 \x20   mov r8, [rsp+56]\n\
                 \x20   mov qword ptr [rsp+32], 0\n\
                 \x20   lea r9, [rsp+40]\n\
                 \x20   call qword ptr [rip+__imp_WriteFile]\n\
                 \x20   mov rax, [rsp+40]\n\
                 \x20   jmp .L_rt_write_fin\n\
                 .L_rt_write_fin:\n\
                 \x20   mov rdi, [rsp+48]\n\
                 \x20   mov rsi, [rsp+56]\n\
                 \x20   mov rdx, [rsp+64]\n\
                 \x20   add rsp, 72\n\
                 \x20   ret\n\n\
                 rt_sys_read:\n\
                 \x20   sub rsp, 72\n\
                 \x20   mov [rsp+48], rdi\n\
                 \x20   mov [rsp+56], rsi\n\
                 \x20   mov [rsp+64], rdx\n\
                 \x20   cmp edi, 0\n\
                 \x20   jne .L_rt_read_err\n\
                 \x20   mov ecx, -10\n\
                 \x20   call qword ptr [rip+__imp_GetStdHandle]\n\
                 \x20   mov rcx, rax\n\
                 \x20   mov rdx, [rsp+56]\n\
                 \x20   mov r8, [rsp+64]\n\
                 \x20   mov qword ptr [rsp+32], 0\n\
                 \x20   lea r9, [rsp+40]\n\
                 \x20   call qword ptr [rip+__imp_ReadFile]\n\
                 \x20   mov rax, [rsp+40]\n\
                 \x20   jmp .L_rt_read_fin\n\
                 .L_rt_read_err:\n\
                 \x20   xor eax, eax\n\
                 .L_rt_read_fin:\n\
                 \x20   mov rdi, [rsp+48]\n\
                 \x20   mov rsi, [rsp+56]\n\
                 \x20   mov rdx, [rsp+64]\n\
                 \x20   add rsp, 72\n\
                 \x20   ret\n\n",
            );
        }
    }
}

pub fn emettre_donnees(sortie: &mut String, plateforme: Plateforme) {
    sortie.push_str(plateforme.section_const());
    sortie.push_str(
        "\nrt_str_nl:\n    .asciz \"\\n\"\n\
         rt_str_null:\n    .asciz \"(null)\"\n\
         rt_str_empty:\n   .asciz \"\"\n\
         rt_const_ten:\n    .long 0, 0x40240000\n\
         rt_const_tenth:\n    .long 0, 0x3fb99999\n\
         rt_pow10:\n    .double 1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15\n\n",
    );
    sortie.push_str(plateforme.section_bss());
    sortie.push_str(
        "\n.align 16\n\
         eval_stack_bottom:\n    .space 8388608\n\
         eval_stack_top:\n\
         heap_start:\n    .space 16777216\n\
         heap_current:\n    .space 8\n\
         rt_num_buf:\n    .space 64\n\
         rt_in_buf:\n    .space 256\n\
         rt_stdin_buf:\n    .space 256\n\
         rt_in_pos:\n    .space 8\n\
         rt_in_len:\n    .space 8\n\n",
    );
    if let Some(note) = plateforme.note_stack() {
        sortie.push_str(note);
        sortie.push('\n');
    }
}
