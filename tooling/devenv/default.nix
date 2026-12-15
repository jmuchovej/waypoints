# SPDX-FileCopyrightText: 2026 John Muchovej
# SPDX-License-Identifier: AGPL-3.0-or-later

# owns `.env` — it describes the repo's environment and configures the two
# substituters that read it.
#
# we apply our own substitution rules because `devenv` expands at _eval_ time
# (instead of at runtime like `mise`) **and** because `mise` silently drops
# default expansions, so definitions like `${PROJECT_ROOT:-{{ config_root }}}`
# can't bridge the behavior.
{
  lib,
  config,
  ...
}:
let
  inherit (lib)
    attrNames
    concatStringsSep
    filter
    foldlAttrs
    mapAttrs
    ;

  anchors = {
    PROJECT_ROOT = config.devenv.root;
  };

  # `.env` carries no `PATH`: mise ignores a `PATH=` line from a dotenv file
  # (it tracks path additions separately, via `_.path`), so the entries live in
  # `.config/mise.toml` for mise and are restated below for the
  # devenv shell, from values nix knows without expanding anything early.
  literals = config.dotenv.resolved;

  # replace every `${NAME}` for which `known` has a value. names it does not
  # cover are left alone for a later pass.
  substitute =
    known: value:
    foldlAttrs (
      acc: name: v:
      lib.replaceStrings [ "\${${name}}" ] [ v ] acc
    ) value known;

  # suppose `.env` chains PROJECT_ROOT → PROJECT_CONFIG_PATH → TREEFMT_CONFIG.
  # since an attrset is unordered, we can't resolve them all in one pass, so we
  # apply up to `${depth}` passes. `${depth}` isn't strictly proportional to the
  # number of substitutions needed, since `substitute` folds over references
  # alphabetically.
  resolve =
    depth: acc:
    if depth == 0 then
      acc
    else
      resolve (depth - 1) (mapAttrs (_: substitute (anchors // acc)) literals);

  # three passes covers every chain `.env` has had; the assertion says when to raise it.
  resolved = resolve 3 literals;

  # the same directories that `.config/mise.toml` adds through `_.path`.
  path-prefix = [ "${config.devenv.root}/tooling/bin" ];
in
{
  imports = [
    ./mise.nix
    ./android.nix
  ];

  dotenv = {
    enable = true;
    filename = ".env";
    substitution = false;
  };

  # a plain definition so it overrides the `mkDefault` `dotenv` applies.
  # anchors are exported too.
  env = resolved // anchors;

  enterShell = ''
    export PATH="${concatStringsSep ":" path-prefix}:$PATH"
  '';

  assertions = [
    (
      let
        # check if there are any unresolved `${...}` remaining so that we can
        # announce it rather than have it surface mysteriously, later.
        unresolved = filter (name: lib.hasInfix "\${" resolved.${name}) (attrNames resolved);
      in
      {
        assertion = unresolved == [ ];
        message = (
          "${config.dotenv.filename} references undefined variables in:"
          + " ${concatStringsSep ", " unresolved}. This can be fixed by:\n"
          + " 1. Defining them earlier in `${config.dotenv.filename}`.\n"
          + " 2. Adding an anchor here (`tooling/devenv/default.nix`).\n"
          + " 3. Raising the number of passes `resolve <N> literals` uses."
        );
      }
    )
  ];
}
