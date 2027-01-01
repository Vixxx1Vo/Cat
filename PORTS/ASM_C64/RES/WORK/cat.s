; Cat C64 6502/6510 assembly smoke port.
; ca65 syntax; linked by cl65 for the Commodore 64.
; Displays a small cat on the 40x25 text screen, then waits for a key.

.export _main

.segment "BASIC"
    .word basic_end
    .word 10
    .byte $9e
    .byte "2061"
    .byte 0
basic_end:
    .word 0

.segment "CODE"
.proc _main
    lda #147
    jsr $ffd2

    ldx #$00
@title:
    lda title,x
    beq @line1
    sta $052a,x
    lda #$01
    sta $d92a,x
    inx
    cpx #$13
    bne @title

@line1:
    ldx #$00
@row1:
    lda cat1,x
    beq @line2
    sta $05a0,x
    lda #$07
    sta $d9a0,x
    inx
    cpx #$0a
    bne @row1

@line2:
    ldx #$00
@row2:
    lda cat2,x
    beq @line3
    sta $05c8,x
    lda #$07
    sta $d9c8,x
    inx
    cpx #$0a
    bne @row2

@line3:
    ldx #$00
@row3:
    lda cat3,x
    beq @wait
    sta $05f0,x
    lda #$07
    sta $d9f0,x
    inx
    cpx #$0a
    bne @row3

@wait:
    jsr $ffe4
    beq @wait
    rts
.endproc

.segment "RODATA"
title:
    .byte 3,1,20,32,47,32,3,15,13,13,15,4,15,18,5,32,54,52,0
cat1:
    .byte 32,32,32,47,28,31,47,28,32,32
cat2:
    .byte 32,32,40,32,15,46,15,32,41,32
cat3:
    .byte 32,32,32,32,62,32,30,32,60,32
