# swf-map

Put messy archived SWF/media files back into clean HTTP paths.

Archives can come from anywhere and have any filenames. Files are matched by SHA-256 hash, so mappings can be shared without distributing the actual media.

## Scope

This can work for any hash-based media mapping, but for now it is mainly intended for Club Penguin SWF/media archives.

## Usage

```sh
cargo run -- \
  --archive /path/to/messy-archive \
  --target /path/to/output \
  --mapping mappings/base \
  --mapping mappings/party-overlay
```

The tool creates symlinks in `--target`.

Later mappings overwrite earlier mappings.

`--target` must not already exist.

Unix only for now.

## Example

Messy archive:

```text
MessyArchive/FairDockRoom.swf
sha256: c74a99b8f971fba348a71f841dece8772244cbe1cce84b6a729d4035717a610a
```

Open mapping:

```text
mappings/fair/play/v2/content/global/rooms/dock.swf
body: c74a99b8f971fba348a71f841dece8772244cbe1cce84b6a729d4035717a610a
```

Resolved output:

```text
target/play/v2/content/global/rooms/dock.swf -> MessyArchive/FairDockRoom.swf
```
