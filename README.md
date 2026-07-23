# schain-resolver

`schain-resolver` walks symbolic link chains one hop at a time and reports the
first cycle it meets. Visited paths are indexed in a map, so a loop is reported
with the hop where it closes instead of a generic failure.

## Quick start

```
cargo run --release -- /usr/bin/python3
```

The installed binary is called `schain`:

```
schain --max-depth 16 --json /usr/bin/python3 /etc/alternatives/editor
```

## Flags

| Flag | Argument | Default | Meaning |
| --- | --- | --- | --- |
| `--max-depth` | `N` | `40` | give up after N hops |
| `--json` | none | off | one JSON object per path |
| `--quiet` | none | off | drop successful output |
| `--help` | none | off | print usage and exit 0 |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | all paths resolved |
| 1 | path or target missing |
| 2 | cycle detected |
| 3 | hop budget exhausted |
| 4 | I/O error |
| 64 | malformed command line |

## Sample run

```
schain /usr/bin/python3
```

```
start:     /usr/bin/python3
hop 1:     /usr/bin/python3 -> python3.12
resolved:  /usr/bin/python3.12
depth:     1
```

## Tests

```
cargo test
```

Link trees are built under the system temp directory and removed afterwards;
the suite covers two-hop chains, self links, dangling targets, and the depth
guard.
