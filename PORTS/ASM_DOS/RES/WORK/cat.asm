; Cat — 8086 real-mode DOS .COM smoke test
; NASM: nasm -f bin cat.asm -o CAT.COM
bits 16
org 100h

start:
    mov dx, message
    mov ah, 09h
    int 21h

    mov ax, 4C00h
    int 21h

message:
    db 13, 10
    db '      /\_/\\', 13, 10
    db '     ( o.o )', 13, 10
    db '      > ^ <', 13, 10
    db 'Cat / 8086 DOS', 13, 10
    db 'Press any key? No - this COM exits cleanly.', 13, 10
    db '$'
