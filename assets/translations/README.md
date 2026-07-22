# Syro Translation Catalogs

This directory contains source translation catalogs for Syro-owned user interface text.

The initial catalogs are intentionally small and cover the Settings language and region
surface first. External upstream syntax, shell commands, file paths, package identifiers,
IPC names, and security policy identifiers must not be translated.

Runtime layout target:

```text
/system/share/locale/<locale>/LC_MESSAGES/<domain>.mo
```

Current status:

- `en`: embedded and source fallback language.
- `en-JM`: initial Jamaican English locale, currently sharing English strings.
- `.mo` compilation is not checked in yet because the i18n build pipeline still needs
  the `cargo xtask i18n compile` implementation.
