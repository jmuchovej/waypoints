Tasks marked `[audit]` end in an observation a human makes outside CI (a
`kind` cluster, a Linux host, a running pod). Record what was observed
in the task's checkbox text when ticking it; do not tick on the strength
of the code alone.

## 1. Library: fixed-port bind and a routable orderer

- [x] 1.1 Add `Endpoint::bind_routable_at(secret, port)` and
      `bind_routable_identity_at(key, port)` to
      `crates/outpost-fabric/src/endpoint.rs` per design.md D2
      (`Minimal`, `clear_ip_transports`, `bind_addr` on both wildcard
      families, portmapper left as `bind_routable` has it); verify a
      `tests/loopback.rs` case binds a chosen free port,
      `bound_sockets()` reports that port on every family bound, and a
      second bind on the same port fails with an error rather than a
      different port
- [x] 1.2 `[audit]` Settle D2's dual-family question on Linux: the full
      `outpost` and `outpost-fabric` suites ran on x86_64-linux inside a
      sandboxed check derivation on the `da-vcx-1` builder (the
      sandbox's own network namespace, loopback only —
      `pkgs.outpost.overrideAttrs { doCheck = true; checkFeatures = [ "outpost/cli" ]; cargoTestFlags = [ "-p" "outpost-fabric" "-p" "outpost" ]; }`),
      and every test passed,
      `routable_bind_lands_on_the_configured_port_and_never_moves` and
      the probe-socket tests included; so the `0.0.0.0:P` + `[::]:P`
      pair binds on Linux as on darwin (iroh's v6 socket is `V6ONLY` on
      both) and the dual-family form stays, with no doc change needed.
      Caveat for a later change, not this one: a kernel with IPv6
      disabled would fail the `[::]` QUIC bind and the Station would not
      start — the probe listener falls back to `0.0.0.0`, the iroh bind
      does not
- [x] 1.3 Add `Station::hosting_orderer_routable_at` and
      `hosting_routable_at` to `crates/outpost/src/station.rs` (a
      private `Bind` enum replaces `build`'s `routable: bool`; the
      fixed-port forms are `_at` siblings so no existing signature
      moves, and port 0 covers the ephemeral routable orderer — the doc
      comment says so); verify
      `cargo test -p outpost --test hosting --test ordering` still
      passes and a new `hosting.rs` case constructs a routable orderer
      on a chosen port and orders a record through it over real QUIC
- [x] 1.4 Run `cargo test -p outpost --test transport`; verify
      `station_source_opens_no_outbound_connections` still counts zero
      `.connect(` in `station.rs`

## 2. CLI: keys, orderer, port, signals, probes, logs, environment

- [x] 2.1 Add `env` to the workspace `clap` entry in `Cargo.toml`; add
      `json` to `outpost`'s own `tracing-subscriber` entry and `axum`
      (workspace) to the `cli` feature in `crates/outpost/Cargo.toml`;
      verify
      `cargo metadata --format-version 1 | yq -p json '.packages[] | select(.name == "clap") | .version'`
      is unchanged and `cargo check -p outpost --features cli` passes
- [x] 2.2 Replace `--orderer` with `--fleet-key-file` and add
      `--key-file`, `--port`, `--log-format` to `StationArgs` in
      `crates/outpost/src/bin/outpost/commands/station.rs`, each with
      its `OUTPOST_*` env name per design.md D6, `--port` defaulting to
      6782 with `0` meaning ephemeral (D12), `--advertise` with
      `value_delimiter = ','`, and the `--advertise` doc example updated
      to `:6782`; verify `outpost station --help` lists every option
      with its environment variable and the 6782 default, `--orderer` is
      rejected as unknown, and a bare `outpost station` in a temp dir
      publishes an address on port 6782
- [x] 2.3 Implement key loading per design.md D3: an explicit
      `--key-file` must exist and be 32 bytes (error names the path;
      nothing is written), the default path keeps load-or-generate,
      `--fleet-key-file` is loaded the same way and selects
      `hosting_orderer_routable`; verify by unit tests on the loader
      function: missing explicit path errors and leaves no file, 31-byte
      file errors naming the path, read-only 32-byte file loads, default
      path generates once and reloads the same key
- [x] 2.4 Add `outpost keygen --out <path>`
      (`crates/outpost/src/bin/outpost/commands/keygen.rs`, registered
      in `main.rs`) writing 32 random bytes with mode `0600` and
      refusing to overwrite; verify a test that `keygen` into a temp dir
      yields a 32-byte `0600` file loadable by the 2.3 loader and that a
      second run against the same path exits non-zero without changing
      the file
- [x] 2.5 Replace `println!` start-up lines with `tracing::info!` events
      carrying the data directory, the orderer state, and the complete
      advertised address as JSON (identical to `station.addr`; its port
      is the probe port too), and add `--log-format json` selecting
      `tracing_subscriber::fmt().json()` in `main.rs` (the format must
      be chosen before the subscriber is installed, so parse the flag or
      read `OUTPOST_LOG_FORMAT` before `CLI::parse` installs logging, or
      install after parsing); verify running
      `outpost station --log-format json` in a temp dir produces lines
      that each parse as a JSON object with `timestamp`, `level`, and
      `fields.message`, and that the address line's JSON equals the
      file's content
- [x] 2.6 Implement D1 shutdown in `station::run`: `select!` over
      SIGTERM (`#[cfg(unix)]`) and SIGINT, then `endpoint().close()`
      under a 10 s timeout, then `Ok(())`; a second signal during the
      close exits immediately; verify by reading the code path and by
      the process test in 3.1
- [x] 2.7 Implement the probe listener per design.md D5: always on; bind
      a `TcpListener` on the wildcard at the `--port` value first, read
      back its port `P`, then build the Station at `P` and serve axum on
      the listener with `/healthz` → 200, `/readyz` → 503 until the
      ready flag flips after the Station is built and `serve_loop` is
      spawned, every other path → 404 with an empty body; a bind failure
      on a configured port ends start-up with an error naming the port,
      while with `--port 0` a UDP failure at `P` drops the listener and
      retries the pair up to eight times; verify with an integration
      test in `crates/outpost/tests/` that drives the listener's router
      directly (ready flag false → 503, true → 200, `/anything` → 404
      empty), the process tests in 3.2 for same-number binding and the
      busy-port refusal, and the retry loop by code reading (a UDP
      collision on a kernel-picked TCP port is not constructible from
      outside the process)
- [x] 2.8 Treat an empty `OUTPOST_ADVERTISE` as absent (the ConfigMap
      default in D10 is empty) and reject a non-empty value that does
      not parse as `SocketAddr`s; verify unit tests on the parse: empty
      → no advertise, `"a:1,b:2"` → error naming the bad entry,
      `"203.0.113.7:6782,[2001:db8::1]:6782"` → two sockets
- [x] 2.9 Rewrite `main.rs`'s module docs: the subcommands are
      `station`, `sync`, and `keygen`; the stale "one Territory per
      Station", "fresh dev fleet key", and `station-run` references go;
      `sync.rs`'s `station-run` mention is corrected while it is open
      (leave `cartograph`'s to its own change); verify
      `rg "station-run|fresh dev fleet key|one Territory per Station" crates/outpost/src/bin`
      finds nothing

## 3. Process-level tests

- [x] 3.1 Add `crates/outpost/tests/signals.rs` (`#[cfg(unix)]`, `libc`
      as a dev-dependency; the spawn/signal/wait harness lives in
      `tests/common/process.rs`) that spawns
      `env!("CARGO_BIN_EXE_outpost")` `station --port 0` (ephemeral, so
      parallel tests never collide on 6782) in a temp dir, waits for the
      address line in its stdout, opens a Vessel subscription to it,
      sends `libc::SIGTERM`, and asserts: the Vessel's session ends with
      a close (not the idle timeout — bound the wait well below
      `IDLE_TIMEOUT`), the child exits with status 0 within 15 s; a
      second case with no sessions asserts exit 0 within 2 s; verify
      `cargo test -p outpost --test signals` passes
- [x] 3.2 In the same harness (as `tests/cli.rs`, beside the keygen
      process test), read the port from the address line and assert
      `/healthz` on TCP at that same port is 200 (this is the
      same-number guarantee in ephemeral mode), `/readyz` reaches 200
      after the address line appears, and `/anything` is 404 with an
      empty body; then have the test hold a TCP listener on a free port
      `Q` and start the binary with `--port Q`, asserting it exits
      non-zero with `Q` in its stderr (never use 6782 itself — a
      developer's Station may be on it); verify the test passes
- [x] 3.3 Add a persistence case to `signals.rs`: register a Territory
      and sync a Notice through the first process, SIGTERM it, start a
      second process on the same data directory and key file, and assert
      the Vessel syncs with the same endpoint identity and the Notice is
      held; verify the test passes (this is the spec's _Stored data is
      intact after a signalled stop_ and _Identity survives replacement
      of the process_ in one run)
- [x] 3.4 Add an ordering case to `signals.rs`: an orderer on a fleet
      key file countersigns a record, is restarted on the same file, and
      a Vessel homed to that fleet (`Replica::bootstrap_with_fleet`)
      accepts the record over sync; verify the test passes and that the
      same scenario with a _different_ fleet key file on restart is
      rejected by the Vessel
- [x] 3.5 Run the per-commit hooks (the tree has no
      `.pre-commit-config.yaml`; `hk` is git-index-driven and cannot
      enumerate a `.git`-less jj workspace, so its steps ran directly):
      `cargo clippy --all-targets` on both crates,
      `cargo test -p outpost -p outpost-fabric` (every suite green),
      `jj fix`/treefmt, `deadnix`/`statix`/`nixf-diagnose` on the Nix
      files, `zizmor` on the workflows, `typos` on the changed paths —
      all green

## 4. Nix package and overlay

- [x] 4.1 Fill `nix/packages/outpost/package.nix` per design.md D8
      (fileset, `-p outpost`, `buildFeatures = ["cli"]`, `outputHashes`
      for `gh-workflow` copied from the app package, version from
      `crates/outpost/Cargo.toml` — pinned to TOML 1.0 for `fromTOML`,
      `meta.mainProgram`); verified the derivation builds on
      aarch64-darwin through the overlay import against the locked
      nixpkgs (a `.git`-less jj workspace cannot run `nix build .#`
      without copying `target/` into the store; the flake path is the
      same derivation) and the result's `bin/outpost station --help`
      lists the group-2 options
- [x] 4.2 Add `outpost` to `nix/overlay.nix` and `packages.outpost` to
      `flake.nix`'s `perSystem`; verified by evaluating the flake's
      outputs with locked inputs and a stubbed `self`: the overlay
      yields `outpost, waypoints, waypoints-nightly, waypoints-preview`,
      and every system's `packages` lists `outpost` beside the three app
      packages
- [x] 4.3 Verify closure hygiene:
      `nix path-info -r <out> | rg -i 'webkitgtk|nodejs|pnpm'` is empty
      on both outputs — darwin (`dnnv68al…-outpost-0.1.0`, 64.0M
      closure) and x86_64-linux (`s7pp9y6k…-outpost-0.1.0`, 71.7M
      closure, built on the `da-vcx-1` remote builder); the image's
      layers are glibc, libgcc, libidn2, libunistring, and the Station
- [x] 4.4 Confirm the `outputHashes` note: `in-tree-workflow-generator`
      has not landed, so the `gh-workflow` entry stays (with a comment
      saying when to drop it); the build in 4.1 succeeded with it

## 5. Container image

- [x] 5.1 Write `nix/packages/outpost/_image.nix` per design.md D9 (as
      amended: `Entrypoint` + `Cmd`, no `WorkingDir`) and expose
      `outpost-image` in `flake.nix` under
      `lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux`; verified by
      the same evaluation as 4.2: `outpost-image` (tag `0.1.0`) is
      listed for `x86_64-linux` and absent from `aarch64-darwin`
- [x] 5.2 `[audit]` Build the image on Linux and run it: x86_64-linux
      built on the `da-vcx-1` remote builder
      (`8d7afc5d…-outpost.tar.gz`, 26M); aarch64-linux built inside an
      OrbStack NixOS machine (`orb create nixos outpost-builder`, which
      shares the Mac filesystem, so the overlay import builds straight
      from the worktree; throttled to `--max-jobs 1 --cores 4` and the
      machine capped at 6 GiB after an unthrottled run starved the whole
      OrbStack VM) — 26M, 8 layers, `outpost:0.1.0`, arm64. Loaded into
      OrbStack's docker (no Rosetta, so arm64 only) and run with
      `--read-only --user 65534:65534 -v …:/data`: the JSON "station
      running" line is logged, `/data` holds `station.key` (0600),
      `station.addr`, and `territories/` with `station.db`, and
      `docker stop` (SIGTERM) exits 0 in 1 s
- [x] 5.3 `[audit]` Verify the image serves with no egress: the Station
      ran on a `docker network create --internal` network (a container
      there has only the link-scope route, no default route, no DNS),
      reachable from the Mac by its container IP (OrbStack routes to
      containers directly); `tests/audit.rs::register_and_sync` dialed
      `192.168.107.2:6782` with the Station's id, registered, synced,
      and a fresh device read the Notice back; the hold appeared on the
      volume and the container stopped with exit 0

## 6. Manifests and tooling

- [x] 6.1 Add `kubeconform`, `kubectl`, and `kind` to
      `waypoints.mise.tools` in `devenv.nix` with `envs = [ "deploy" ]`
      and `"deploy"` to `waypoints.mise.environments` (aqua specs per
      design.md Context); verified re-entering the shell regenerated
      `.config/mise.deploy.toml` (kind 0.32.0, kubectl 1.37.0,
      kubeconform 0.8.0), `just mise-lock` populated
      `.config/mise.deploy.lock` for all three tools
      (`mise-lock --check` passes), and the tools ran for
      `just deploy::lint`
- [x] 6.2 Write
      `deploy/kubernetes/base/{kustomization,statefulset,service,configmap,secrets.example}.yaml`
      per design.md D10, with `containerPort: 6782` declared for UDP and
      for TCP, the probes on `httpGet` port 6782, the `--advertise`
      two-step and the both-protocols note for NetworkPolicy authors
      explained in a comment block at the top of `kustomization.yaml`,
      and the example Secret file carrying placeholder values plus a
      comment showing
      `outpost keygen --out station.key && kubectl create secret generic outpost-station-key --from-file=station.key`;
      verify `kubectl kustomize deploy/kubernetes/base` renders without
      error
- [x] 6.3 Add `deploy/justfile` with `lint`
      (`kubectl kustomize deploy/kubernetes/base | kubeconform -strict -summary -ignore-missing-schemas=false`),
      `kind-up`, `kind-load`, `kind-apply`, and register
      `mod deploy "deploy/justfile"` in the root `justfile`; verify
      `just deploy::lint` passes and that misspelling
      `terminationGracePeriodSeconds` in a scratch copy makes it fail
      naming the StatefulSet and field
- [x] 6.4 Write
      `deploy/kubernetes/kind/{kustomization,kind-config}.yaml`
      (NodePort patch on the Service, `extraPortMappings` UDP 30782 →
      host 6782); verify `kubectl kustomize deploy/kubernetes/kind`
      renders a NodePort Service and `just deploy::lint` extended to the
      overlay also passes
- [x] 6.5 Add `treefmt`/`prek` coverage for `deploy/**/*.yaml` if the
      YAML formatter in `.config/treefmt.toml` does not already include
      the directory (it does: `*.{yaml,yml}` with no path restriction,
      so nothing to add); verified `jj fix` leaves the files unchanged
      after formatting

## 7. End-to-end on kind and close-out

- [x] 7.1 `[audit]`
      `just deploy::kind-up && just deploy::kind-load && just deploy::kind-apply`
      with Secrets created from `outpost keygen`, on kind 0.32 under
      OrbStack: the pod was Ready 10 s after apply on a Bound 10 Gi
      local-path claim; `kubectl logs` shows the JSON "station running"
      line with `orderer: true` and the overlay's advertised
      `127.0.0.1:6782`; the applied pod context is
      `runAsNonRoot, runAsUser/runAsGroup/fsGroup 65534, seccomp RuntimeDefault`
      and the container's
      `readOnlyRootFilesystem, allowPrivilegeEscalation false, drop ALL`;
      through the API proxy `/readyz` and `/healthz` answer 200 and
      `/anything` does not. Found and fixed on the way: `kind-apply`
      used the current kubectl context, which OrbStack's own Kubernetes
      had taken back — the recipe now pins `--context kind-<cluster>`
- [x] 7.2 `[audit]` The kind overlay already sets
      `OUTPOST_ADVERTISE=127.0.0.1:6782`; with no app on hand the Vessel
      is `tests/audit.rs` (ignored tests driven by
      `OUTPOST_AUDIT_ADDR`): `register_and_sync` registered a Territory
      through the host's UDP mapping, pushed a Notice, and a fresh
      device read it back from the pod. Two corrections to the task
      text: the Station has no registration log line to show (nothing
      logs at info on `Register`; worth adding later), and the image has
      no shell for `kubectl exec`, so the hold was listed on the node's
      local-path directory instead — `territories/<64-hex>.db` beside
      `station.db`
- [x] 7.3 `[audit]` `kubectl delete pod outpost-0` while
      `tests/audit.rs::subscription_survives_replacement` held a
      subscription: the session closed 0.5 s after the delete (an
      orderly close, not the 45 s idle reap), the replacement object
      appeared at +3 s and was Ready at +10 s, the harness resynced
      against the same address 10.2 s after the close and found the
      Notice still served; the replacement logged the same endpoint id
      with 0 restarts; events show
      `Killing → Stopping container station` then the new pod — all well
      inside the 60 s grace
- [x] 7.4 `[audit]` Scaled to 0 (pod gone at +3 s; the claim stayed
      Bound on the same volume) and back to 1: the same claim and volume
      were reused, the endpoint id is unchanged, 0 restarts, and the
      harness read the Notice back. Readiness sampled at 0.5 s:
      `/readyz` answered at +2 s while the pod was still
      `Running / Ready=False`, and Ready came at +7 s — the gate holds;
      with one small Territory the storage scan is sub-second, so the
      503 window itself was not observed, only the pre-bind
      connection-refused one (the single `Unhealthy` event, which is the
      readiness probe, not the startup probe, and caused no restart).
      **Then with 300 Territories** (`tests/audit.rs::register_many`,
      160 ms each through the host mapping; 301 holds, 617 descriptors):
      the replacement's scan took five seconds and `/readyz` never
      answered during it — the listener was bound but not yet served, so
      probes hung in the backlog (see design D5's amendment). Fixed by
      serving the routes before the Station is built;
      `tests/readiness.rs` now asserts the 503 phase against the binary
      with 300 real holds (observed 68 ms → 2.38 s on the Mac). Repeated
      on kind with the rebuilt image, sampling `/readyz` every 50 ms
      through `kubectl proxy`: the Station's own 503 (empty body, unlike
      the API server's) from +16.2 s to 200 at +19.4 s — a 3.2 s
      not-ready window over 301 holds, with "station running" logged 3.6
      s after the container started, 618 descriptors, 0 restarts. Also
      observed: with 301 holds open the old pod took about 15 s to
      terminate (3 s with one), still well inside the 60 s grace
- [x] 7.5 Correct
      `.agents/skills/waypoints-architecture/references/architecture.md`
      §10: the "crash recovery is unverified" item is removed from the
      cannot-yet-do list (it is not a gap any more), and the backup item
      that follows now names the `storage` spec requirement and the
      `crash_recovery`/`durability` tests as the verified posture;
      verified `rg unverified` finds nothing
- [x] 7.6 Run `jj fix` and the hook steps across the whole change
      (`jj fix` over every commit in the stack changed nothing; clippy,
      cargo-test, deadnix/statix/nixf, zizmor, and typos as in 3.5);
      verified `just check-generated` passes once the regenerated files
      are committed, and `just deploy::lint` passes
