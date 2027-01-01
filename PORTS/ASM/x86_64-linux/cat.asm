; NASM Linux x86-64 smoke port; persistent CRUSH.log + unclean-run marker.
global _start
section .data
logname db "CRUSH.log",0
marker db ".cat-running",0
started db "ASM Linux x86-64 session started",10
started_len equ $-started
unclean db "Previous ASM session ended unexpectedly",10
unclean_len equ $-unclean
runmsg db "running",10
runlen equ $-runmsg
msg db " /\_/\\",10,"( o.o )",10," > ^ <",10,"Cat ASM / Linux x86-64",10
len equ $-msg
section .text
_start:
 ; Check whether the prior run marker survived.
 mov eax,2
 mov edi,marker
 xor esi,esi
 xor edx,edx
 syscall
 test rax,rax
 js .write_log
 mov rdi,rax
 mov eax,3
 syscall
 mov eax,2
 mov edi,logname
 mov esi,1089
 mov edx,420
 syscall
 test rax,rax
 js .write_log
 mov rdi,rax
 mov eax,1
 mov rsi,unclean
 mov edx,unclean_len
 syscall
 mov eax,3
 syscall
.write_log:
 mov eax,2
 mov edi,logname
 mov esi,1089
 mov edx,420
 syscall
 test rax,rax
 js .marker
 mov rdi,rax
 mov eax,1
 mov rsi,started
 mov edx,started_len
 syscall
 mov eax,3
 syscall
.marker:
 mov eax,2
 mov edi,marker
 mov esi,577
 mov edx,420
 syscall
 test rax,rax
 js .display
 mov rdi,rax
 mov eax,1
 mov rsi,runmsg
 mov edx,runlen
 syscall
 mov eax,3
 syscall
.display:
 mov eax,1
 mov edi,1
 mov rsi,msg
 mov edx,len
 syscall
 ; Clean exit: remove marker so the next run is not reported as a crash.
 mov eax,87
 mov edi,marker
 syscall
 mov eax,60
 xor edi,edi
 syscall
