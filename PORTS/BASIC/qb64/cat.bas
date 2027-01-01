' QB64-PE compact reference demo; not a legacy BASIC dialect port.
DIM choice AS STRING
PRINT "CAT BASIC / QB64-PE"
PRINT "0 - Main    1 - Mini    Q - Quit"
INPUT "Choice"; choice
IF UCASE$(choice) = "Q" THEN SYSTEM
IF choice <> "0" AND choice <> "1" THEN choice = "1"
IF choice = "0" THEN
 PRINT "      /\_/\\"
 PRINT "     ( o.o )"
 PRINT "      > ^ <"
ELSE
 PRINT " /\_/\\"
 PRINT "( o.o )"
 PRINT " > ^ <"
END IF
OPEN "CRUSH.log" FOR APPEND AS #1
PRINT #1, "QB64-PE port started"
CLOSE #1
PRINT "Press any key to exit."
SLEEP
SYSTEM
