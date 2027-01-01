' Cat - QBASIC 4.5 / Windows 95 DOS VM smoke test
' Text-mode only. This is not yet the shared 72-frame animation player.

CLS
COLOR 7, 0
LOCATE 2, 25
PRINT "CAT - WINDOWS 95 / QBASIC"
LOCATE 5, 28
PRINT " /\_/\\"
LOCATE 6, 28
PRINT "( o.o )"
LOCATE 7, 28
PRINT " > ^ <"
LOCATE 10, 20
PRINT "16-bit DOS BASIC compatibility test"
LOCATE 12, 20
PRINT "Press any key to exit..."

DO
    key$ = INKEY$
LOOP WHILE key$ = ""

CLS
END
