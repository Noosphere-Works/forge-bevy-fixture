{
  description = "A fixture for forge's Bevy release jobs: a Bevy app, a CLI and a gpui app";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    # forge at its main branch, whose recipes and release jobs this repository proves.
    forge = {
      url = "github:noosphere-works/forge";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    inputs@{ flake-parts, forge, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-darwin"
      ];

      perSystem =
        { pkgs, system, ... }:
        let
          inherit (forge.lib) rust;

          # The Cargo workspace: `Cargo.toml` at the root, crates in `crate/`.
          workspace = rust.workspace {
            inherit pkgs system;
            root = ./.;
          };
          # The Bevy app: its web build, and its four release targets.
          game = rust.bevy {
            inherit workspace;
            crate = "game";
          };
          tool = rust.cli {
            inherit workspace;
            crate = "tool";
          };
          # The gpui app.
          panel = rust.desktop {
            inherit workspace;
            crate = "panel";
          };
        in
        {
          packages = {
            default = workspace.defaultPackage;
            game = game.package;
            tool = tool.package;
            panel = panel.package;
          };

          # What forge's release workflow reads, per piece.
          legacyPackages.npRelease = {
            game = game.release;
            tool = tool.release;
            panel = panel.release;
          };

          devShells.default = pkgs.mkShell {
            # The windows' libraries, by engine; what a window process people
            # run needs to start, and what tests that draw need (both empty
            # on macOS).
            inputsFrom = [ workspace.window.devInputs ];
            NP_WINDOW_RUN_ENV = builtins.toJSON workspace.window.runEnvironment;
            NP_WINDOW_TEST_ENV = builtins.toJSON workspace.window.testEnvironment;

            packages = [
              workspace.toolchain
              # The web build's binder, at the version Cargo.lock locks.
              workspace.wasmBindgen
              pkgs.static-web-server
            ];
          };

          formatter = pkgs.nixfmt;
        };
    };
}
