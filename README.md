# whogit

Extract contributor emails from git repositories.

![demo](demo.png)

## Installation

```bash
cargo install --path .
```

## Usage

```bash
whogit <repo_url_or_path>
```

### Examples

```bash
whogit https://github.com/user/repo.git
whogit .
whogit --show-noreply https://github.com/user/repo.git
whogit --format json https://github.com/user/repo.git
```

### Options

| Flag             | Description                                |
| ---------------- | ------------------------------------------ |
| `--show-noreply` | Include `@users.noreply.github.com` emails |
| `--format json`  | Save results to `whogit.json`              |
