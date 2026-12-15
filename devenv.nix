# SPDX-FileCopyrightText: 2025 John Muchovej
# SPDX-License-Identifier: AGPL-3.0-or-later

{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:
{
  stdenv = pkgs.clangStdenv;

  imports = [ ./tooling/devenv ];

  cachix.pull = [
    "waypoints"
    "waypoints-dev"
  ];

  waypoints.mise = {
    # `MISE_ENV` targets **units of work** rather than actors. a contributor without
    # `nix` names the lanes they work in (since there's no `development` union).
    # this works because `MISE_ENV` takes a comma-separated list, allowing composition.
    environments = [
      "xtask"
      "test"
      "devtools"
      "build-desktop"
      "build-mobile"
      "website"
      "dist"
    ];

    # when `envs = [ ]` (the default), a tool is placed in:
    # `.config/mise/conf.d/tools.toml`. tools should be placed in lanes according to
    # necessity. when `envs = null` the tool is omitted entirely from mise generation.
    tools = {
      just = {
        package = pkgs.just;
        spec = "aqua:casey/just";
      };
      typst = {
        package = config.languages.typst.package;
        spec = "aqua:typst/typst";
      };
      nixfmt = {
        package = pkgs.nixfmt-rs;
        spec = "github:Mic92/nixfmt-rs";
        envs = [ "devtools" ];
      };
      ktfmt = {
        package = pkgs.ktfmt;
        spec = "github:facebook/ktfmt";
        envs = [ "devtools" ];
      };
      rubocop = {
        package = pkgs.rubocop;
        spec = "gem:rubocop";
        depends = [ config.waypoints.mise.tools.ruby.spec ];
        envs = [ "devtools" ];
      };
      typos = {
        package = pkgs.typos;
        spec = "aqua:crate-ci/typos";
        envs = [ "devtools" ];
      };
      oxfmt = {
        package = pkgs.oxfmt;
        spec = "npm:oxfmt";
        depends = [ config.waypoints.mise.tools.node.spec ];
        envs = [ "devtools" ];
      };
      oxipng = {
        package = pkgs.oxipng;
        spec = "aqua:oxipng/oxipng";
        envs = [ "devtools" ];
      };
      tombi = {
        package = pkgs.tombi;
        spec = "aqua:tombi-toml/tombi";
        envs = [ "devtools" ];
      };
      zizmor = {
        package = pkgs.zizmor;
        spec = "aqua:zizmorcore/zizmor";
        envs = [ "devtools" ];
      };
      hk = {
        package = pkgs.hk;
        spec = "aqua:jdx/hk";
        envs = [ "devtools" ];
      };
      lychee = {
        package = pkgs.lychee;
        spec = "aqua:lycheeverse/lychee";
        envs = [ "devtools" ];
      };
      keep-sorted = {
        package = pkgs.keep-sorted;
        spec = "aqua:google/keep-sorted";
        envs = [ "devtools" ];
      };
      deadnix = {
        package = pkgs.deadnix;
        envs = null;
      };
      statix = {
        package = pkgs.statix;
        envs = null;
      };
      nixf-diagnose = {
        package = pkgs.nixf-diagnose;
        envs = null;
      };
      treefmt = {
        package = pkgs.treefmt;
        spec = "aqua:numtide/treefmt";
        os = [
          "linux"
          "macos"
        ];
        envs = [ "devtools" ];
      };
      kubeconform = {
        package = pkgs.kubeconform;
        spec = "aqua:yannh/kubeconform";
        envs = [ "dist" ];
      };
      kubectl = {
        package = pkgs.kubectl;
        spec = "aqua:kubernetes/kubernetes/kubectl";
        envs = [ "dist" ];
      };
      kind = {
        package = pkgs.kind;
        spec = "aqua:kubernetes-sigs/kind";
        envs = [ "dist" ];
      };
      sops = {
        package = pkgs.sops;
        envs = null;
      };
      age = {
        package = pkgs.age;
        envs = null;
      };
      op = {
        package = pkgs._1password-cli;
        spec = "aqua:1password/cli";
      };
      wrangler = {
        package = pkgs.wrangler;
        spec = "npm:wrangler";
        depends = [ config.waypoints.mise.tools.node.spec ];
        envs = [ "website" ];
      };
      yq = {
        package = pkgs.yq-go;
        spec = "aqua:mikefarah/yq";
      };
      secretspec = {
        package = pkgs.secretspec;
        spec = "aqua:cachix/secretspec";
      };
      fastlane = {
        package = pkgs.fastlane;
        envs = null;
      };
      xcodegen = {
        package = pkgs.xcodegen;
        spec = "aqua:yonaskolb/XcodeGen";
        os = [ "macos" ];
        envs = [ "build-mobile" ];
      };
      # since we don't ship a gradlew, we project it into `mise` so that CI uses the
      # same major version as in devshells.
      gradle = {
        package = pkgs.gradle;
        spec = "aqua:gradle/gradle";
        envs = [ "build-mobile" ];
      };
      # The CI build cache: sccache fronts rustc and the C compilers, and
      # rclone moves directory snapshots to and from the same R2 bucket. The
      # build lanes, and the xtask lane whose planners compile the toolchain
      # on every run — every lane that compiles under an environment.
      sccache = {
        package = pkgs.sccache;
        spec = "aqua:mozilla/sccache";
        envs = [
          "build-desktop"
          "build-mobile"
          "xtask"
        ];
      };
      rclone = {
        package = pkgs.rclone;
        spec = "aqua:rclone/rclone";
        envs = [
          "build-desktop"
          "build-mobile"
          "xtask"
        ];
      };
      cargo-tauri = {
        package = pkgs.cargo-tauri;
        spec = "aqua:tauri-apps/tauri/cargo-tauri";
      };
      cargo-nextest = {
        package = pkgs.cargo-nextest;
        spec = "aqua:nextest-rs/nextest/cargo-nextest";
        envs = [ "test" ];
      };
      nushell = {
        package = pkgs.nushell;
        spec = "aqua:nushell/nushell";
      };
      nufmt = {
        package = pkgs.nufmt;
        spec = "aqua:nushell/nufmt";
        # the nix variant is `{version}-{extra}` which doesn't resolve against
        # the aqua registry, so we trim everything after `{version}-`.
        version = lib.head (lib.splitString "-" (toString pkgs.nufmt.version));
        envs = [ "devtools" ];
      };
      cargo-deny = {
        package = pkgs.cargo-deny;
        spec = "aqua:EmbarkStudios/cargo-deny";
        envs = [ "devtools" ];
      };
      cargo-about = {
        package = pkgs.cargo-about;
        envs = null;
      };
      mbx = {
        # nixpkgs' cargo hook forces the *-sys crates onto system libraries; mbx's flake supplies none.
        package = inputs.mbx.packages.${pkgs.stdenv.hostPlatform.system}.mbx.overrideAttrs (prev: {
          nativeBuildInputs = prev.nativeBuildInputs ++ [ pkgs.pkg-config ];
          buildInputs = (prev.buildInputs or [ ]) ++ [
            pkgs.aws-lc
            pkgs.openssl
            pkgs.zstd
          ];
        });
        spec = "github:jdx/mr-boxington";
        envs = [ "devtools" ];
      };
      git-cliff = {
        package = pkgs.git-cliff;
        spec = "aqua:orhun/git-cliff";
        envs = [
          "test"
          "xtask"
        ];
      };
      node = {
        package = config.languages.javascript.package;
        spec = "core:node";
      };
      pnpm = {
        package = config.languages.javascript.pnpm.package;
        spec = "aqua:pnpm/pnpm";
        depends = [ config.waypoints.mise.tools.node.spec ];
      };
      deno = {
        package = config.languages.deno.package;
        spec = "core:deno";
        envs = [ "website" ];
      };
      # since only `rubocop` needs ruby, we don't need it in the base env.
      ruby = {
        package = config.languages.ruby.package;
        spec = "core:ruby";
        envs = [ "devtools" ];
      };
      # ! despite `envs = null`: `tooling/devenv/android.nix` reads this package's
      # ! version into the generated `libs.versions.toml`. this, then, pins the Gradle
      # ! Kotlin plugin. since Gradle never looks for `kotlinc`, projecting it into
      # ! `mise` would install a `kotlinc` that goes un-called.
      kotlin = {
        package = pkgs.kotlin;
        envs = null;
      };
    };
  };

  delta.enable = true;

  waypoints.android = {
    agp.version = "8.13.2";
    build-tools.version = "35.0.0";
    sdk.target.version = "36";
    sdk.compile.version = "36";
    platforms.extra = [ "30" ];
    ndk.version = "30.0.16138531";
    # re-relativize the project-path so that `files.${project-path}` writes sensibly
    project-path = lib.removePrefix "${config.devenv.root}/" config.env.TAURI_ANDROID_PROJECT_PATH;
  };

  # `devenv shell -P emulator` for an AVD. off by default: the emulator and its
  # system images are ~20 GB that neither a build nor CI needs, and nothing
  # generated into the tree depends on them.
  profiles.emulator.module.waypoints.android.emulator.enable = true;

  packages = with pkgs; [
    act
    cargo-binstall
    cargo-expand
    fd
    git
    imagemagick
    jujutsu
    maestro
    mise
    ripgrep
  ];

  languages.rust = {
    enable = true;
    lsp.enable = true;
    toolchainFile = ./rust-toolchain.toml;
  };
  enterShell = ''
    export PATH="${config.waypoints.mise.tools.mbx.package}/libexec/mbx:$PATH"
  '';
  languages.deno.enable = true;
  languages.ruby.enable = true;
  languages.kotlin.enable = true;
  languages.java.enable = true;
  languages.javascript = {
    enable = true;
    lsp.enable = true;
    pnpm.enable = true;
    pnpm.package = pkgs.pnpm_11;
    pnpm.install.enable = true;
  };
  languages.typescript = {
    enable = true;
    lsp.enable = true;
  };
  languages.typst = {
    enable = true;
    # universe packages from nixpkgs, so rendering never fetches.
    # re-attach the `version` to `withPackages` so `mise` can pin the compiler's.
    package =
      pkgs.typst.withPackages (ps: [
        ps.typewind_0_2_0
        ps.xmlit_0_1_3
      ])
      // {
        inherit (pkgs.typst) version;
      };
    lsp.enable = true;
    fontPaths = [
      "${pkgs.google-fonts.override { fonts = [ "Albert Sans" ]; }}/share/fonts/truetype"
      "${pkgs.monaspace.static}/share/fonts/opentype"
      "${pkgs.twemoji-color-font}/share/fonts/truetype"
      "${pkgs.noto-fonts-color-emoji}/share/fonts/noto"
    ];
  };

  tasks."waypoints:sync-deny-targets" = {
    description = "Sync .cargo/deny.toml graph.targets from rust-toolchain.toml";
    package = pkgs.nushell;
    after = [ "devenv:enterShell" ];
    execIfModified = [
      "rust-toolchain.toml"
      ".config/deny.toml"
    ];
    exec = builtins.readFile ./tooling/devenv/bin/sync-deny-targets;
  };
}
