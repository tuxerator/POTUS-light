{
  inputs = {
    fenix.url = "github:nix-community/fenix";
    ravedude.url = "github:tuxerator/avr-hal?dir=ravedude";
    nixpkgs.url = "nixpkgs/nixos-unstable";
  };
  outputs = { self, nixpkgs, ravedude, fenix }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
    in {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          pkgs.pkgsCross.avr.buildPackages.gcc
          pkgs.avrdude
          ravedude.packages.${system}.default
          (fenix.packages.${system}.fromToolchainFile {
            file = ./rust-toolchain.toml;
            sha256 = "sha256-lMLAupxng4Fd9F1oDw8gx+qA0RuF7ou7xhNU8wgs0PU=";
          })
        ];
      };
    };
}
