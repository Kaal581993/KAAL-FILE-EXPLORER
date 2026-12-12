#!/usr/bin/env bash
# KaaL File Explorer — Auto Drive Detection, NTFS & Filesystem Error Diagnostic/Recovery Script
set -u

DEVICE="${1:-}"
ACTION="${2:-diagnose}" # diagnose | fix-ntfs | mount

echo "=== KaaL Drive & Filesystem Diagnostics ($(date '+%Y-%m-%d %H:%M:%S')) ==="
echo ""

echo "[1/4] Block Devices & Partitions (lsblk):"
if command -v lsblk >/dev/null 2>&1; then
  lsblk -o NAME,KNAME,LABEL,FSTYPE,SIZE,MOUNTPOINT,TRAN,RM,RO,MODEL
else
  echo "  lsblk not found (install util-linux)"
fi
echo ""

echo "[2/4] Storage Driver & Tooling Check:"
for cmd in udisksctl ntfsfix ntfs-3g mount.ntfs3 fsck.exfat smartctl gio; do
  if command -v "$cmd" >/dev/null 2>&1; then
    echo "  [OK] $cmd -> $(command -v "$cmd")"
  else
    echo "  [MISSING] $cmd"
  fi
done
if [ -r /proc/filesystems ]; then
  echo "  Kernel filesystems (ntfs/exfat/vfat): $(grep -E 'ntfs|exfat|vfat|ext4|btrfs' /proc/filesystems | tr '\n' ' ')"
fi
echo ""

echo "[3/4] Recent Kernel Storage / USB / SD / NTFS Messages:"
if command -v journalctl >/dev/null 2>&1; then
  journalctl -k -n 25 --no-pager 2>/dev/null | grep -iE 'ntfs|usb|mmc|sd[a-z]|nvme|exfat|i/o error|dirty|readonly|hiber' | tail -n 15 || echo "  No recent storage warnings in journalctl."
elif command -v dmesg >/dev/null 2>&1; then
  dmesg 2>/dev/null | grep -iE 'ntfs|usb|mmc|sd[a-z]|nvme|exfat|i/o error|dirty|readonly|hiber' | tail -n 15 || echo "  dmesg unavailable without root."
fi
echo ""

if [ -n "$DEVICE" ]; then
  echo "[4/4] Target Device Check: $DEVICE"
  lsblk -f "$DEVICE" 2>/dev/null || true
  if [ "$ACTION" = "fix-ntfs" ]; then
    echo "Attempting NTFS dirty-bit clear with ntfsfix -d $DEVICE ..."
    if [ "$(id -u)" -eq 0 ]; then
      ntfsfix -d "$DEVICE" && udisksctl mount -b "$DEVICE" --no-user-interaction || true
    elif command -v pkexec >/dev/null 2>&1; then
      pkexec ntfsfix -d "$DEVICE" && udisksctl mount -b "$DEVICE" --no-user-interaction || true
    else
      sudo ntfsfix -d "$DEVICE" && udisksctl mount -b "$DEVICE" --no-user-interaction || true
    fi
  elif [ "$ACTION" = "mount" ]; then
    udisksctl mount -b "$DEVICE" --no-user-interaction || true
  fi
else
  echo "[4/4] Tip: Pass a partition (e.g. $0 /dev/sda1 diagnose|fix-ntfs|mount) for targeted recovery."
fi
