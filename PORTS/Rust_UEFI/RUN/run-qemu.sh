#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
sh "$ROOT/RUN/build.sh"

command -v qemu-system-x86_64 >/dev/null 2>&1 || {
  echo "qemu-system-x86_64 is required." >&2
  exit 127
}

CODE=""
VARS=""
for candidate in /usr/share/OVMF/OVMF_CODE.fd /usr/share/edk2/x64/OVMF_CODE.fd /usr/share/qemu/OVMF_CODE.fd; do
  if [ -f "$candidate" ]; then CODE=$candidate; break; fi
done
for candidate in /usr/share/OVMF/OVMF_VARS.fd /usr/share/edk2/x64/OVMF_VARS.fd /usr/share/qemu/OVMF_VARS.fd; do
  if [ -f "$candidate" ]; then VARS=$candidate; break; fi
done
[ -n "$CODE" ] && [ -n "$VARS" ] || {
  echo "OVMF_CODE.fd and OVMF_VARS.fd were not found. Install the OVMF firmware package." >&2
  exit 2
}

ESP="$ROOT/build/esp"
mkdir -p "$ESP/EFI/BOOT"
cp "$ROOT/RES/WORK/target/x86_64-unknown-uefi/release/cat_uefi.efi" "$ESP/EFI/BOOT/BOOTX64.EFI"
cp "$VARS" "$ROOT/build/OVMF_VARS.fd"

exec qemu-system-x86_64 \
  -machine q35 -m 256M \
  -drive if=pflash,format=raw,unit=0,readonly=on,file="$CODE" \
  -drive if=pflash,format=raw,unit=1,file="$ROOT/build/OVMF_VARS.fd" \
  -drive if=none,id=esp,format=raw,file=fat:rw:"$ESP" \
  -device qemu-xhci -device usb-storage,drive=esp
