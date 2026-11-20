Depends on the `OUTPOST_STATION_*` rename of the five existing station
options on `worktree/deployable-station`.

## 1. The events table

- [ ] 1.1 Add `Database::delete_where<C>(filter) -> u64` to
      `crates/bedrock/src/database.rs` beside `update_where`, rendering
      the same filter into a `DELETE`; verify a bedrock test against the
      real engine that deletes rows matching `lt` on an indexed `i64`
      column and leaves the rest
- [ ] 1.2 Add `EventRow` to `crates/outpost-hold/src/station_hold.rs`
      with the columns in design.md D1 — `id: EventSeq(i64)`, `at: i64`
      (indexed), `kind: String` (indexed), `territory: Option<[u8; 32]>`
      (indexed), `member`, `device` as `Option<[u8; 32]>`, `reason`,
      `data`, `address` as `Option<String>`, `count`, `since`,
      `duration_ms`, `close_ms`, `open_sessions`, `port` as
      `Option<i64>`, `orderer`, `timed_out` as `Option<bool>` — deriving
      `Default`; add `append_event`, `events_since(seq, limit)`,
      `prune_events_before(cutoff)` (excluding the highest id), and the
      next-sequence read at open; verify hold tests against the real
      engine: the schema has one scalar column per field and no document
      column, sequences continue across a reopen, `events_since` pages
      in order, the prune removes old rows and keeps the newest even
      when it is older than the cutoff

## 2. The Station's events and diagnostics

- [ ] 2.1 Add the `event!` macro and `Station::record` path per
      design.md D1 in `crates/outpost/src/station.rs` — a struct literal
      over `EventRow::default()` and the `tracing` call from one field
      list, append to the hold, then emit with `seq`; on a failed append
      emit the `events table write failed` diagnostic and no event;
      verify a unit test over a hosting Station that one registration
      yields one row and that the row's fields equal the line's
      (captured with a `tracing` test subscriber), and that a misspelled
      field name in a scratch call does not compile
- [ ] 2.2 Give `register` the `Refusal` enum and
      `Result<Registered { new }, Refusal>` return, recording
      `territory registered` with `territory` and `member` for a new
      hold and `registration refused` with the reason otherwise, and
      emitting a `territory re-registered` diagnostic at debug for a
      repeat; verify
      `cargo test -p outpost --test hosting --test admission --test fleet`
      passes, the wire ack is unchanged, and a repeat registration adds
      no row
- [ ] 2.3 In `dispatch`, record `session refused` with `reason`
      (`bad hello`, `not served`, `not a member`, `unexpected frame`)
      and the known `territory`/`member`, replacing the field-less
      `unexpected request frame` warning; verify the admission tests
      pass and a non-member `Open` yields exactly one `session refused`
      row with `reason = not a member`
- [ ] 2.4 In `subscribe_session`, set a reap reason at each loop exit
      and record `subscription reaped` (`idle`, `lagged`, `closed`) with
      `territory`, `member`, `device`; emit `subscription parked` as a
      debug diagnostic; verify
      `cargo test -p outpost --test liveness --test subscription` passes
      and the reaped-idle case yields a row with `reason = idle`
- [ ] 2.5 At the `OrderRequest` arm, record `order refused` with
      `territory`, `member`, and `reason` (`not served`, `no fleet key`,
      `does not chain`), distinguishing the arm-level refusals from
      `Replica::order` returning `None`, and emit `order granted` as a
      debug diagnostic; verify the ordering tests pass and a submission
      to a storage-only Station yields `no fleet key`
- [ ] 2.6 Convert the remaining string warnings in `station.rs` and the
      three in `vessel.rs`'s subscription worker to diagnostics with
      `territory` (and `error`) fields; verify
      `rg "warn!\(\"" crates/outpost/src` finds no field-less warning
      that names a Territory in its text
- [ ] 2.7 Add `Station::live_sessions()` maintained by `serve_loop`;
      verify a test that two parked subscriptions report 2 and then 0
      after both close
- [ ] 2.8 Coalesce `session refused` and `registration refused` per
      design.md D8: an in-memory map keyed by (remote address, reason)
      with a 60 s window, the first refusal recorded at once with
      `count` 1, later ones counted, expired entries flushed as one
      event with `count` and `since` whenever any event is recorded and
      at `shutting down`; verify an in-process test over a hosting
      Station where one caller is refused 500 times within the window
      yields exactly two rows (`count` 1, then `count` 499 with `since`
      at the first), that two callers from different addresses yield
      separate rows, and that `tests/signals.rs`'s parked case shows the
      tail flushed before `station stopped`

## 3. The binary

- [ ] 3.1 Add `jiff` to the `cli` feature in `crates/outpost/Cargo.toml`
      and `--retention-period` (`OUTPOST_STATION_RETENTION_PERIOD`, a
      `jiff::Span`, default `3mo`) to `commands/station.rs`, computing
      the cutoff by subtracting the span from the zoned current time and
      refusing a span shorter than one day with an error naming the
      option; verify unit tests on the parse (`6wk`, `90d`, `3 months`,
      `P90D` accepted; `12h` and `0d` refused; `3mo` is three calendar
      months, not 90 days), and a process test that
      `--retention-period 12h` exits non-zero while
      `outpost station --help` shows the default and the option's help
      says a months period follows the calendar while a period in days
      is exact
- [ ] 3.2 Add the prune task per design.md D4: spawned beside the serve
      loop once the hold is open, prunes at start-up and on a tick (an
      hour; the interval is a constructor parameter for tests), aborted
      at shutdown; verify a unit test with a short tick that a row older
      than the period is gone after one tick while the newest row
      survives, and that `tests/signals.rs` still sees a clean exit with
      the task running
- [ ] 3.3 Record `holds loaded` (`count`, `duration_ms`) around the
      Station constructor, `shutting down` (`open_sessions`) on the
      signal, and `station stopped` (`close_ms`, `timed_out`) after the
      close, replacing the two existing lines; turn `station running`
      into an event through the same path with `port`, `address`,
      `data`, `orderer`; verify the readiness process test's log shows
      `holds loaded` with `count = 300` and `tests/signals.rs` reads
      `open_sessions = 1` in the parked case
- [ ] 3.4 Name `RUST_LOG` and the `outpost=info` default in
      `outpost station`'s long help (`main.rs` keeps its `EnvFilter`);
      verify the help text shows both

## 4. Tests over the contract

- [ ] 4.1 Write `crates/outpost/tests/events.rs` holding the spec's
      table of kinds as data (kind, level, required fields) and driving
      the binary through register, refused register (a non-Owner), sync
      as a non-member, subscribe-and-idle (short liveness via the
      in-process path where the binary cannot reach it), order against a
      storage-only Station, and SIGTERM, asserting for each kind that a
      row exists in `station.db` (opened read-only after the process
      exits) with the field in its own column and that the JSON log
      carries one record with the same kind, fields, and `seq`; verify
      every table row is asserted and the test passes
- [ ] 4.2 Add the sentinel case: author a Notice whose plaintext is a
      fixed 32-byte sentinel, sync it with the floor at
      `RUST_LOG=outpost=trace`, and assert the sentinel, the hex of the
      ciphertext, and the envelope bytes appear in no event row's
      columns and in no log line; verify it passes, and that a
      deliberately leaky diagnostic of a payload in a scratch build
      fails it
- [ ] 4.3 Add the retention cases: start a Station with
      `--retention-period 1d`, insert a row dated three days ago
      directly into `station.db` between runs, restart, and assert the
      row is gone while the newest event remains; with only old rows
      present assert the next event's sequence continues from the kept
      newest; and with `6wk`, a row dated seven weeks ago is pruned
      while one dated five weeks ago is kept; verify all pass
- [ ] 4.4 Add the floor cases from the spec: at the default floor every
      event for a registration, a refused registration, a reaped
      subscription, and a stop appears once and no diagnostic does; at
      `RUST_LOG=outpost=debug` the repeat-registration diagnostic
      appears; at `RUST_LOG=outpost=warn` no `territory registered` line
      appears but the row exists; verify all three pass
- [ ] 4.5 Add the failed-write case: make `station.db` read-only between
      runs, register a Territory, and assert the registration succeeds,
      the log carries the `events table write failed` diagnostic, and no
      `territory registered` record; if the engine does not refuse
      writes on a read-only file, verify the path instead by a unit test
      that closes the hold before a `record` and asserts the diagnostic,
      and say so in the test
- [ ] 4.6 Add the storage-less case: a `Station::new` seeded Station
      serves a sync and emits no event record at any floor; verify it
      passes

## 5. Reference, manifests, close-out

- [ ] 5.1 Add the table of kinds, the events-versus-diagnostics rule,
      the metadata-only rule, the retention period, and the definitions
      of commodore and the `OUTPOST_STATION_*` convention to the sync
      section of
      `.agents/skills/waypoints-architecture/references/architecture.md`;
      verify the table matches the spec row for row
- [ ] 5.2 Add commented `RUST_LOG` and
      `OUTPOST_STATION_RETENTION_PERIOD` entries with their defaults to
      `distribution/kubernetes/base/statefulset.yaml`; verify
      `just dist::kubernetes::lint` passes
- [ ] 5.3 Run `jj fix -s @` and the hook steps (clippy, cargo-test
      across `bedrock`, `outpost-hold`, `outpost`, treefmt, typos);
      verify all green
