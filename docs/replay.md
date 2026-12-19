# Replay a run

A trace captures the order and values of console and clock operations in one sequential execution. Use a trace as a regression test when a change should preserve those observations.

```sh
krygo run examples/session.kg --record driver.ktr
krygo replay examples/session.kg driver.ktr
```

The second command compiles the current file. The executable reads saved inputs and timestamps, compares each output and echoes verified lines. It exits with status 1 on a mismatch. The original program can change between runs as long as the observed events agree.

A compiled application supports the same operations directly.

```sh
krygo build examples/session.kg -o session
./session --record session.ktr
./session --replay session.ktr
```

## Reading an event number

For the session example, a successful trace contains the following operations.

| Event | Kind | Meaning |
| --- | --- | --- |
| 1 | `out` | The prompt |
| 2 | `in` | The typed name |
| 3 | `clock` | A Unix timestamp in milliseconds |
| 4 | `out` | The greeting |
| 5 | `out` | The timestamp message |

A changed greeting produces `output mismatch at event 4`. Removing the input call produces a mismatch at event 2, when the program requests a clock reading. A successful replay needs an explicit end marker and no trailing data.

## File format and limits

The first line is `krygo-trace 1`. Each event occupies one line containing the event kind, a tab and the hexadecimal representation of the UTF-8 payload. A clock reading uses its decimal text as the payload. Successful completion writes an `end` record with an empty payload. A crash can leave a partial recording.

Recording uses exclusive file creation. On Unix the requested permissions are owner read and write. The default Git ignore rules exclude `*.ktr`. **Anyone with access to a trace can recover the inputs and outputs.** Use fictional data. Never commit recordings containing secrets.

A passing replay establishes equality of the recorded effects for that run. It cannot inspect intermediate memory, step backward through instructions or reconstruct failed executions from incomplete traces. Replay still executes the current program. Use trusted code and traces.
