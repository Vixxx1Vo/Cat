; Cat NASM Linux x86-64 resource-streaming smoke port.
; Selects and reads the independent text animation file from RES/TEXT.
; Build from PORTS/ASM: nasm -f elf64 RES/WORK/x86_64-linux/cat.asm -o build/cat.o
global _start
section .data
menu db "CAT / select animation",10,"0 - Main",10,"1 - Mini",10,"Q - Quit",10
menu_len equ $-menu
main_path db "RES/TEXT/3Df.txt",0
mini_path db "RES/TEXT/3Df2.txt",0
err db "CAT ERROR: cannot open selected RES/TEXT resource",10
err_len equ $-err
section .bss
choice resb 8
buffer resb 4096
section .text
_start:
 mov eax,1
 mov edi,1
 mov rsi,menu
 mov edx,menu_len
 syscall
 mov eax,0
 xor edi,edi
 mov rsi,choice
 mov edx,8
 syscall
 cmp byte [choice],'q'
 je .exit
 cmp byte [choice],'Q'
 je .exit
 cmp byte [choice],'1'
 je .mini
 mov r12,main_path
 jmp .open
.mini:
 mov r12,mini_path
.open:
 mov eax,2
 mov rdi,r12
 xor esi,esi
 xor edx,edx
 syscall
 test rax,rax
 js .error
 mov r13,rax
.read:
 mov eax,0
 mov rdi,r13
 mov rsi,buffer
 mov edx,4096
 syscall
 test rax,rax
 jle .close
 mov rdx,rax
 mov eax,1
 mov edi,1
 mov rsi,buffer
 syscall
 jmp .read
.close:
 mov eax,3
 mov rdi,r13
 syscall
 jmp .exit
.error:
 mov eax,1
 mov edi,2
 mov rsi,err
 mov edx,err_len
 syscall
 mov edi,2
 jmp .done
.exit:
 xor edi,edi
.done:
 mov eax,60
 syscall
