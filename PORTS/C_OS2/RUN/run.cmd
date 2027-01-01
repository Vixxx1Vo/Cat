@echo off
if not exist build\CAT.EXE (
  echo CAT.EXE is missing. Build this port with Open Watcom first.
  exit 1
)
build\CAT.EXE
