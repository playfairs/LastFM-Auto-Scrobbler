{ pkgs }:

pkgs.mkShell {
  buildInputs = with pkgs; [ black isort ruff ];
  shellHook = ''
    echo "Python formatter environment is ready."
  '';
}
