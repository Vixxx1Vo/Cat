; NASM Linux x86-64 smoke port; prints a compact cat and exits.
global _start
section .data
msg db " /\_/\\",10,"( o.o )",10," > ^ <",10,"Cat ASM / Linux x86-64",10
len equ $-msg
section .text
_start:
 mov eax,1
 mov edi,1
 mov rsi,msg
 mov edx,len
 syscall
 mov eax,60
 xor edi,edi
 syscall
