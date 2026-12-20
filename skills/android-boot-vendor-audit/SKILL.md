---
name: android-boot-vendor-audit
description: "Use when the user wants to unpack Android boot.img or vendor_boot images, inspect init.rc, kernel cmdline, and SELinux."
---

# Android Boot & Vendor Image Audit

## Overview

Inspects `boot.img`, `init_boot.img`, and `vendor_boot.img` headers (`ANDROID!`), unpacks the ramdisk CPIO archive, and reviews `init*.rc` services, `fstab`, kernel cmdline, and `sepolicy` boundaries.

**Tools:** `unpack_bootimg`, `magiskboot` (read-only unpack), `cpio`, `lz4`, `strings`

**Not for:** Rooting devices, bypassing Verified Boot (AVB), or modifying boot images.

## Workflow

1. Confirm the `.img` path (`boot`, `init_boot`, `vendor_boot`, or `super` dump) and keep extraction strictly read-only.
2. Parse the `ANDROID!` header (`v0`–`v4`) for page size, kernel cmdline, OS version/patch level, and ramdisk compression (`gzip`, `lz4`).
3. Decompress and extract the ramdisk CPIO into an isolated staging directory.
4. Inspect `init*.rc`, `fstab.*`, and `default.prop` / `build.prop` for custom `service` definitions, socket paths, `ro.debuggable`, and `ro.adb.secure`.
5. Summarize image header metadata, boot cmdline flags, and ramdisk services.

## Output Format

```markdown
# Android Boot Image Audit: <boot.img>

## Header Metadata
- **Header Version:** `v<n>`
- **OS / Patch Level:** `<version>` · `<YYYY-MM>`
- **Cmdline:** `<observed kernel cmdline>`

## Ramdisk Services & Props
| Source File | Entry / Service | Detail |
| --- | --- | --- |
| `init.vendor.rc` | `service vendor_daemon` | Runs `/vendor/bin/daemon` as `system` |
```

## Common Pitfalls

- Do not skip `vendor_boot` on Android 11+ (header v3/v4)—DTBs and vendor ramdisks moved out of `boot.img`.
- Do not forget `init_boot.img` on Android 13+ holds the generic ramdisk while `boot.img` holds only the kernel.
- Do not extract CPIO archives with root privileges; use `--no-absolute-filenames` in a temp folder.
- Do not miss `ro.boot.*` kernel cmdline properties overriding `default.prop`.
