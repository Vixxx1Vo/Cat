@echo off
if not exist build mkdir build
wcl -bt=os2 -fe=build\CAT.EXE RES\WORK\cat.c
if errorlevel 1 exit 1
echo Built build\CAT.EXE
