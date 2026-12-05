# Shotsmith from the GitHub release tarball (prebuilt, no Rust), patched for Nix.
# `desktop = true` keeps the desktop entry and icons; `false` is the standalone form with the binaries,
# man pages and completions only.
{ lib, stdenv, fetchurl, autoPatchelfHook, makeWrapper, installShellFiles
, libGL, libxkbcommon, libx11, libxcursor, libxrandr, libxi, wayland, desktop ? true }:

let
  release = lib.importJSON ./release.json;
  src = release.${stdenv.hostPlatform.system} or (throw "shotsmith: no release for ${stdenv.hostPlatform.system}");
  # The editor loads these at run time (winit and glutin dlopen them).
  runtimeLibs = [ libGL libxkbcommon libx11 libxcursor libxrandr libxi wayland ];
in
stdenv.mkDerivation {
  pname = if desktop then "shotsmith" else "shotsmith-standalone";
  inherit (release) version;

  src = fetchurl { inherit (src) url sha256; };

  nativeBuildInputs = [ autoPatchelfHook makeWrapper installShellFiles ];
  buildInputs = [ stdenv.cc.cc.lib ];

  dontConfigure = true;
  dontBuild = true;

  installPhase = ''
    runHook preInstall
    install -Dm755 bin/shotsmith $out/bin/shotsmith
    install -Dm755 bin/shotsmith-editor $out/bin/shotsmith-editor
    installManPage share/man/man1/*.1
    installShellCompletion --bash --name shotsmith share/bash-completion/completions/shotsmith
    installShellCompletion --zsh share/zsh/site-functions/_shotsmith
    installShellCompletion --fish share/fish/vendor_completions.d/shotsmith.fish
    install -Dm644 LICENSE $out/share/licenses/shotsmith/LICENSE
    install -Dm644 Inter-OFL.txt $out/share/licenses/shotsmith/Inter-OFL.txt
  '' + lib.optionalString desktop ''
    mkdir -p $out/share
    cp -a share/applications share/icons $out/share/
  '' + ''
    runHook postInstall
  '';

  postFixup = ''
    wrapProgram $out/bin/shotsmith-editor --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
  '';

  meta = {
    description = "Make App Store and Google Play screenshots from raw app screenshots";
    homepage = "https://shotsmith.weirdbrains.com";
    license = lib.licenses.bsd3;
    platforms = [ "x86_64-linux" "aarch64-linux" ];
    mainProgram = "shotsmith";
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
