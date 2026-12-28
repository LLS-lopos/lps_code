pub fn emettre_runtime(sortie: &mut String) {
    sortie.push_str(
        r#".intel_syntax noprefix
.globl _start

_start:
    and rsp, -16
    lea r12, [rip+eval_stack_top]
    lea rax, [rip+heap_start]
    mov [rip+heap_current], rax
    call principal
    mov rdi, rax
    mov eax, 60
    syscall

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

rt_strlen:
    xor eax, eax
.L_strlen_loop:
    cmp byte ptr [rdi+rax], 0
    je .L_strlen_fin
    inc rax
    jmp .L_strlen_loop
.L_strlen_fin:
    ret

rt_write:
    mov rdx, rsi
    mov rsi, rdi
    mov edi, 1
    mov eax, 1
    syscall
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
    mov rdx, rsi
    mov rsi, rdi
    xor edi, edi
    xor eax, eax
    syscall
    mov rcx, rax
    test rcx, rcx
    jz .L_read_fin
    cmp byte ptr [rsi+rcx-1], 10
    jne .L_read_fin
    dec rcx
.L_read_fin:
    mov byte ptr [rsi+rcx], 0
    mov rax, rcx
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
    xorpd xmm2, xmm2
    movsd xmm3, [rip+rt_const_ten]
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
    mulsd xmm2, xmm3
    movzx eax, dl
    sub eax, '0'
    cvtsi2sd xmm0, eax
    addsd xmm2, xmm0
    inc rdi
    jmp .L_parse_f_int
.L_parse_f_after_int:
    cmp dl, '.'
    jne .L_parse_f_fin
    inc rdi
    movsd xmm4, [rip+rt_const_tenth]
.L_parse_f_frac:
    mov dl, [rdi]
    cmp dl, '0'
    jb .L_parse_f_fin
    cmp dl, '9'
    ja .L_parse_f_fin
    movzx eax, dl
    sub eax, '0'
    cvtsi2sd xmm0, eax
    mulsd xmm0, xmm4
    addsd xmm2, xmm0
    mulsd xmm4, xmm3
    inc rdi
    jmp .L_parse_f_frac
.L_parse_f_fin:
    test ecx, ecx
    jz .L_parse_f_ret
    mov rax, 0x8000000000000000
    movq xmm0, rax
    xorpd xmm2, xmm0
.L_parse_f_ret:
    movq rax, xmm2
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
    cmp rsi, rdx
    jge .L_liste_sup_fin
    mov rax, [rdi+16]
.L_liste_sup_loop:
    cmp rsi, rdx
    jge .L_liste_sup_fin
    mov rcx, [rax+rsi*8+8]
    mov [rax+rsi*8], rcx
    inc rsi
    jmp .L_liste_sup_loop
.L_liste_sup_fin:
    dec qword ptr [rdi]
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
}

pub fn emettre_donnees(sortie: &mut String) {
    sortie.push_str(
        r#".section .rodata
rt_str_nl:
    .asciz "\n"
rt_str_null:
    .asciz "(nul)"
rt_const_ten:
    .long 0, 0x40240000
rt_const_tenth:
    .long 0, 0x3fb99999

.section .bss
.align 16
eval_stack_bottom:
    .space 8388608
eval_stack_top:
heap_start:
    .space 16777216
heap_current:
    .space 8
rt_num_buf:
    .space 64
rt_in_buf:
    .space 256

.section .note.GNU-stack,"",@progbits
"#,
    );
}
