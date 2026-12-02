{
  description = "Advent of Code 2026";

  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs = inputs: {
    devShells = builtins.mapAttrs (system: pkgs: {
      default = pkgs.mkShell {
        packages = with pkgs; [
          cargo
          rust-analyzer
          rustc
          rustfmt
          bacon
          clippy
        ];
      };
    }) inputs.nixpkgs.legacyPackages;
  };
}
