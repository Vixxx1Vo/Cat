' QB64-PE compact reference demo; not a legacy BASIC dialect port.
DIM choice AS STRING
IF _FILEEXISTS(".cat-running") THEN
 OPEN "CRUSH.log" FOR APPEND AS #1
 PRINT #1, "Previous QB64-PE session ended unexpectedly"
 CLOSE #1
END IF
OPEN ".cat-running" FOR OUTPUT AS #2
PRINT #2, "running"
CLOSE #2
OPEN "CRUSH.log" FOR APPEND AS #1
PRINT #1, "QB64-PE session started"
CLOSE #1
PRINT "CAT BASIC / QB64-PE"
PRINT "0 - Main    1 - Mini    Q - Quit"
INPUT "Choice"; choice
IF UCASE$(choice) = "Q" THEN KILL ".cat-running": SYSTEM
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
KILL ".cat-running"
PRINT "Press any key to exit."
SLEEP
SYSTEM
