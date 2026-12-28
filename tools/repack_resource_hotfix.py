#!/usr/bin/env python3
"""Repack a verified HMOD's resource-only fix while preserving its exact WASM.

A content-only repair must not change the manifest, guest metadata, module,
IDs, or any unrelated entry. The input SHA is deliberately pinned to the
already production-loader-verified build; a future hotfix needs its own pin.
"""
import argparse
import copy
import hashlib
from pathlib import Path
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SOURCE_SHA = "de4764454d91d517ce46f09ed93f990ca724e265a511845bec4d47da5079fd0b"
WASM_SHA = "8b00fdaa51a8c5db88bae90f01fcc903efa35650538bbb1acd9349e8974dced5a7138f968ef8d0239b360bcdfdfc376695b65bb7cb560f039ad3201834f20d37"
FIX = "data/annoying_villagers_nclr/horizon/entity_type/infected_the_most_moist_burrit0.json"

def main():
    p = argparse.ArgumentParser()
    p.add_argument("verified_input", type=Path)
    p.add_argument("output_dir", type=Path)
    a = p.parse_args()
    if hashlib.sha256(a.verified_input.read_bytes()).hexdigest() != SOURCE_SHA:
        raise SystemExit("unexpected input HMOD")
    a.output_dir.mkdir(parents=True, exist_ok=True)
    output = a.output_dir / "烦人的村民.hmod"
    if output.exists():
        raise SystemExit("refusing to overwrite output")
    with zipfile.ZipFile(a.verified_input) as old:
        names = old.namelist()
        assert len(names) == len(set(names)), "duplicate ZIP member"
        assert old.testzip() is None
        manifest = tomllib.loads(old.read("horizon-mod.toml").decode())
        assert manifest["id"] == "annoying_villagers_nclr"
        assert manifest["name"] == "烦人的村民"
        assert manifest["wasm"]["sha512"] == WASM_SHA
        assert hashlib.sha512(old.read("mod.wasm")).hexdigest() == WASM_SHA
        assert FIX in names
        assert not any(n.endswith((".minisig", ".sig")) for n in names), "signed input"
        replacement = (ROOT / FIX).read_bytes()
        assert old.read(FIX) != replacement
        with zipfile.ZipFile(output, "x") as new:
            new.comment = old.comment
            for info in old.infolist():
                new.writestr(copy.copy(info), replacement if info.filename == FIX else old.read(info.filename))
        with zipfile.ZipFile(output) as new:
            assert new.testzip() is None
            assert new.namelist() == names
            changed = [n for n in names if old.read(n) != new.read(n)]
            assert changed == [FIX], changed
            assert new.read(FIX) == replacement
            assert hashlib.sha512(new.read("mod.wasm")).hexdigest() == WASM_SHA
    print(f"Patched exactly one resource; manifest and previously verified WASM are byte-identical.")
    print(f"SHA256: {hashlib.sha256(output.read_bytes()).hexdigest()}")
    print(output)

if __name__ == "__main__":
    main()
