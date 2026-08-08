{
  description = "Last.fm Scrobbler development flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.11";
    flake-utils.url = "github:numtide/flake-utils";
    treefmt-nix.url = "github:numtide/treefmt-nix";
  };

  outputs = { self, nixpkgs, flake-utils, treefmt-nix }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        python = pkgs.python310;
        pythonEnv =
          python.withPackages (ps: with ps; [ aiohttp python-dotenv typer ]);
        formatters = (treefmt-nix.lib.evalModule pkgs (_: {
          projectRootFile = ".git/config";
          programs = {
            nixfmt.enable = true;
            toml-sort.enable = true;
            black.enable = true;
          };
        })).config.build;
      in {
        packages.default = pythonEnv;

        devShells = {
          default = pkgs.mkShell {
            buildInputs =
              [ pythonEnv pkgs.black pkgs.isort pkgs.ruff pkgs.git ];
            shellHook = ''
              echo "Entering Last.fm Scrobbler development shell"
            '';
          };
        };

        formatter = formatters.wrapper;
        checks.formatting = formatters.check self;

        nixosConfigurations = { };

        apps.default = {
          type = "app";
          program = [ "${pythonEnv.interpreter}" "-m" "main" ];
        };
      });
}
