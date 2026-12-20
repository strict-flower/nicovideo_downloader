{
  pkgs ? import <nixpkgs> { },
  ffmpeg ? pkgs.ffmpeg,
  ...
}: pkgs.stdenv.mkDerivation (finalAttrs: {
  name = "nicovideo-downloader";
  src = ./.;

  nativeBuildInputs = [
    pkgs.pkg-config
    pkgs.rustc
    pkgs.cargo
    pkgs.openssl
    pkgs.rustPlatform.cargoSetupHook
    pkgs.rustPlatform.cargoBuildHook
    pkgs.rustPlatform.cargoInstallHook
    pkgs.makeWrapper
  ];
  buildInputs = [
    ffmpeg
  ];
  cargoDeps = pkgs.rustPlatform.importCargoLock {
    lockFile = ./Cargo.lock;
  };
  cargoBuildType = "release";
  postFixup = ''
    wrapProgram $out/bin/nicovideo_downloader --prefix PATH : ${pkgs.lib.makeBinPath [ ffmpeg ]}
  '';
})
