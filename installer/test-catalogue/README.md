# Test catalogue (test only)

This folder holds a catalogue that lists Engine release `0.2.0a15`, signed with a **test key**. The private key, `test-signing-key.txt`, is published here on purpose, so anyone can sign with it. Only tests and check builds (the `test-catalogue` feature) trust its public key, `test-public-key.txt`. A real catalogue never uses this key.

To list another Engine release, run from `installer/`:

```text
pnpm catalogue:build --engine <version> --sequence <n> --out test-catalogue/catalogue.json
pnpm catalogue:sign test-catalogue/catalogue.json test-catalogue/test-signing-key.txt
```
