# Contributing

Thanks for helping improve AppleSkin for Sunrise.

## Before you start

- Read [`docs/DEVELOPING.md`](docs/DEVELOPING.md) for the build, check and test commands.
- Keep changes focused on one problem.
- Do not include personal information, local paths, logs, built `.smod` files or screenshots with account names.
- Keep the existing attribution to squeek502 and Xileon-exe intact.

## Development loop

```sh
cargo sunrise-mod check
cargo test
cargo sunrise-mod build
```

Load the built mod in a Sunrise profile and check the affected HUD, tooltip or F3 path. The full validation checklist is in the development guide.

## Pull requests

- Describe the problem and the fix.
- Mention the Sunrise build you tested.
- Include screenshots for visible HUD changes.
- Note any compatibility or repinning requirements.
- Do not add AI-generated code without saying so; the project has an AI-assistance disclosure in the README.

## Reporting bugs

Use the bug report issue template. Include the AppleSkin version, Sunrise build, steps to reproduce, and the relevant part of `logs/latest.log`.

## Security

Do not report security problems in a public issue. See [`SECURITY.md`](SECURITY.md).
