"""Makes the Android emulator usable without KVM: patch_emulator.py <original> <patched>

Without hardware virtualisation (cloud machines) the app shows a white page in the
emulator, while phones are fine. The emulated CPU answers "the largest integer"
where a real x86 answers "the smallest" when a floating point number does not fit
into an integer (cvttsd2si and relatives), and the JavaScript engine checks for
exactly that answer. This rewrites the constants in the conversion helpers.

Made for emulator 37.3.10, file emulator/qemu/linux-x86_64/qemu-system-x86_64-headless.
Another version keeps the helpers elsewhere; then nothing is written.
"""

import struct
import sys

HELPERS = (0x825520, 0x8269B0)
SIZE_OF_PROGRAM_HEADER = 56

source, target = sys.argv[1:]
with open(source, "rb") as f:
    data = bytearray(f.read())

headers = struct.unpack_from("<Q", data, 0x20)[0]
count = struct.unpack_from("<H", data, 0x38)[0]
start = end = 0
for i in range(count):
    kind, _, offset, address, _, size = struct.unpack_from("<IIQQQQ", data, headers + SIZE_OF_PROGRAM_HEADER * i)
    if kind == 1 and address <= HELPERS[0] < address + size:
        start, end = (offset + h - address for h in HELPERS)

code = data[start:end]
int32 = int64 = moves = 0
i = 0
while i < len(code):
    if code[i:i + 5] == b"\xb8\xff\xff\xff\x7f":  # mov eax, INT32_MAX
        code[i:i + 5] = b"\xb8\0\0\0\x80"
        int32 += 1
    if code[i:i + 10] == b"\x48\xb8" + b"\xff" * 7 + b"\x7f":  # mov rax, INT64_MAX
        if code[i + 10:i + 13] != b"\x48\xff\xc0":  # unless inc rax makes it right
            code[i + 2:i + 10] = b"\0" * 7 + b"\x80"
            int64 += 1
        i += 10
        continue
    if code[i:i + 4] == b"\x48\x0f\x44\xc1":  # cmove rax, rcx: positive overflow
        code[i:i + 4] = b"\x90" * 4
        moves += 1
    i += 1

if not (int32 and int64 and moves):
    sys.exit("The helpers are not where they were in 37.3.10. Nothing is written.")
data[start:end] = code
with open(target, "wb") as f:
    f.write(data)
print(f"Patched {int32} + {int64} constants and {moves} moves")
