; NASM Linux x86-64 smoke port; appends a startup line to CRUSH.log.
global _start
section .data
logname db "CRUSH.log",0
logmsg db "ASM Linux x86-64 session started",10
loglen equ $-logmsg
msg db " /\_/\\",10,"( o.o )",10," > ^ <",10,"Cat ASM / Linux x86-64",10
len equ $-msg
section .text
_start:
 ; open("CRUSH.log", O_WRONLY|O_CREAT|O_APPEND, 0644)
 mov eax,2
 mov edi,logname
 mov esi,1089
 mov edx,420
 syscall
 test rax,rax
 js .display
 mov rdi,rax
 mov eax,1
 mov rsi,logmsg
 mov edx,loglen
 syscall
 mov eax,3
 syscall
.display:
 mov eax,1
 mov edi,1
 mov rsi,msg
 mov edx,len
 syscall
 mov eax,60
 xor edi,edi
 syscall
