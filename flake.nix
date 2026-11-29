{
  description = "last.fm auto scrobbler";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.11";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
    nox.url = "github:playfairs/nox";
    treefmt-nix.url = "github:numtide/treefmt-nix";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay, nox, treefmt-nix }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ rust-overlay.overlays.default ];
        };
        noxPackage = nox.packages.${system}.default;
        rustToolchain = pkgs.rust-bin.stable.latest.default;
        rustPlatform = pkgs.makeRustPlatform {
          cargo = rustToolchain;
          rustc = rustToolchain;
        };
        package = rustPlatform.buildRustPackage {
          pname = "lfas";
          version = "1.0.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.pkg-config ];
          buildInputs = pkgs.lib.optionals pkgs.stdenv.isDarwin
            [ pkgs.darwin.apple_sdk.frameworks.Security ];
        };
        formatter = (treefmt-nix.lib.evalModule pkgs
          (import ./nix/formatter.nix)).config.build.wrapper;
      in {
        packages.default = package;
        apps.default = flake-utils.lib.mkApp { drv = package; };
        formatter = formatter;
        devShells.default = pkgs.mkShell {
          packages = [
            rustToolchain
            pkgs.cargo
            pkgs.clippy
            pkgs.rustfmt
            pkgs.pkg-config
            noxPackage
          ];
          shellHook = ''
            export PATH="${noxPackage}/bin:$PATH"
          '';
        };
      });
}
