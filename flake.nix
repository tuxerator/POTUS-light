{
  inputs = {
    fenix.url = "github:nix-community/fenix";
    ravedude.url = "github:tuxerator/avr-hal?dir=ravedude";
    nixpkgs.url = "nixpkgs/nixos-unstable";

    rust-overlay.url = "github:oxalica/rust-overlay";
  };
  outputs = { self, nixpkgs, rust-overlay, ravedude, fenix }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;

        overlays = [ (import rust-overlay) ];
      };
    in {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          pkgs.pkgsCross.avr.buildPackages.gcc
          pkgs.avrdude
          ravedude.packages.${system}.default
          (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
        ];
      };
    };
}
