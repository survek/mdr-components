# mdr-components

Example components for [mdr](https://mdr.dev) documents: `Stat`, `Bar` and
`Release`. Each renders in the browser, the terminal and as plain text.

## Use it

In a single `.mdr` file, with the version on the import line:

````mdr
```mdr
import (
    ui "github.com/survek/mdr-components@v0.1.1"
    release "github.com/survek/mdr-components/release@v0.1.1"
)
```

<ui.Stat label="Deploys" value="14" delta="+3" />
````

Or in a docs project: `mdr mod tidy` adds it to `mdr.mod` and `mdr.sum`.
`mdr mod pin doc.mdr` writes each import's fingerprint (`h1:…`) into the doc.

| Package | Components |
|---|---|
| `github.com/survek/mdr-components` | `Stat`, `Bar` |
| `github.com/survek/mdr-components/release` | `Release` |

`mdr components github.com/survek/mdr-components` lists the props.

## Work on it

```sh
mdr view example/index.mdr   # uses this folder, not GitHub (see example/mdr.mod)
mdr test                     # builds every package and renders every doc
```

## Release

```sh
git tag v0.1.1 && git push origin v0.1.1
```

Never move or delete a pushed tag: the checksum server has recorded its hash,
and mdr refuses code that differs. Fix things in a new version instead.
