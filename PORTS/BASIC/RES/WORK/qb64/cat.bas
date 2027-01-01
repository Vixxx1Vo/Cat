' Cat QB64-PE resource-driven text player.
' Animation frames live in RES/TEXT/3Df.txt and 3Df2.txt, not in this source.
DIM choice AS STRING
DIM resource AS STRING
DIM lineText AS STRING
DIM quitFlag AS INTEGER
SCREEN 0
CLS
PRINT "CAT BASIC / select animation"
PRINT "0 - Main"
PRINT "1 - Mini"
PRINT "Q - Quit"
DO
    choice = UCASE$(INPUT$(1))
    IF choice = "Q" THEN SYSTEM
LOOP UNTIL choice = "0" OR choice = "1"
IF choice = "0" THEN
    resource = "RES/TEXT/3Df.txt"
ELSE
    resource = "RES/TEXT/3Df2.txt"
END IF

DO
    IF _FILEEXISTS(resource) = 0 THEN
        PRINT "CAT ERROR: cannot open "; resource
        END
    END IF
    OPEN resource FOR INPUT AS #1
    CLS
    DO WHILE NOT EOF(1)
        LINE INPUT #1, lineText
        IF lineText = "---FRAME---" THEN
            _LIMIT 10
            IF INKEY$ = "q" OR INKEY$ = "Q" THEN quitFlag = -1: EXIT DO
            CLS
        ELSE
            PRINT lineText
        END IF
    LOOP
    CLOSE #1
    IF quitFlag THEN EXIT DO
LOOP
SYSTEM
