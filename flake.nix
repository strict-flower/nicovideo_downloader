{
  description = "build";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.11";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system: 
    let
      pkgs = import nixpkgs {
        system = system;
      };
    in
      {
        devShells.default = pkgs.mkShell rec {
          nativeBuildInputs = [ pkgs.pkg-config pkgs.openssl ];
          buildInputs = with pkgs; [
            rustup
            ffmpeg
          ];
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (buildInputs ++ nativeBuildInputs);
          PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
          shellHook = ''
            export PS1="(dev) > "
          '';
        };
        packages = {
          nicovideo-downloader = import ./default.nix { inherit pkgs; };
          default = self.packages.${system}.nicovideo-downloader;
        };
      }
    );
}
