@echo off
rem Run this from the BASIC_Windows95 port directory in the Windows 95 DOS prompt.
qbasic /run RES\WORK\cat.bas
if errorlevel 1 echo QBASIC could not run the Cat source. Check that QBASIC.EXE is on PATH.
