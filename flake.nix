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
        python = pkgs.python312;
        pythonEnv =
          python.withPackages (ps: with ps; [ aiohttp python-dotenv typer pip setuptools wheel ]);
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
              if [ -d .venv ]; then
                . .venv/bin/activate
              else
                ${pythonEnv.interpreter} -m venv .venv
                . .venv/bin/activate
                python -m pip install --upgrade pip setuptools wheel
              fi
              echo "Activated .venv (use 'deactivate' to exit)"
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
