; Cat — Z80 / CP/M 2.2 .COM smoke test
; Pasmo: pasmo --bin cat.asm CAT.COM
        ORG     0100H

start:  LD      DE,message
        LD      C,9
        CALL    5
        RET

message:
        DB      13,10
        DB      '      /\_/',13,10
        DB      '     ( o.o )',13,10
        DB      '      > ^ <',13,10
        DB      'Cat / Z80 CP-M',13,10
        DB      '$'

        END     start
