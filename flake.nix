{
  description = "VapourOS — Pure anomalyco/blood v0.0.25 workspace";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
      bloodVersion = "0.0.25";
      bloodTarball = pkgs.fetchurl {
        url = "https://github.com/anomalyco/blood/releases/download/v${bloodVersion}/blood-${bloodVersion}-x86_64-unknown-linux-gnu.tar.gz";
        sha256 = "0c5e90877eda2a174500dbe02f37b35b0c5e771a7e60919b3eb42cb517fd7e84";
      };
      blood = pkgs.stdenv.mkDerivation {
        pname = "blood";
        version = bloodVersion;
        src = bloodTarball;
        nativeBuildInputs = [ pkgs.autoPatchelfHook ];
        buildInputs = [ pkgs.stdenv.cc.cc.lib pkgs.zlib ];
        installPhase = ''
          mkdir -p $out/bin $out/share
          cp -r . $out/share/blood
          ln -s $out/share/blood/blood $out/bin/blood
        '';
      };
    in
    {
      packages.${system}.blood = blood;

      devShells.${system}.default = pkgs.mkShell {
        packages = [ blood pkgs.clang pkgs.lld pkgs.git ];
        shellHook = ''
          export BLOOD_TOOLCHAIN=local
          export BLOOD_OFFLINE=1
        '';
      };

      checks.${system}.verify = pkgs.runCommand "vapouros-blood-verify" {
        nativeBuildInputs = [ blood pkgs.clang pkgs.lld pkgs.findutils ];
      } ''
        cp -r ${self} src
        chmod -R u+w src
        cd src
        ! find . -not -path './.git/*' \( \
          -name '*.rs' -o -name 'Cargo.toml' -o -name '*.c' -o -name '*.cpp' \
          -o -name '*.h' -o -name '*.py' -o -name '*.js' -o -name '*.ts' \
          -o -name '*.qml' -o -name '*.glsl' -o -name '*.hlsl' \
        \) | grep -q .
        BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood check
        BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood lint
        BLOOD_TOOLCHAIN=local BLOOD_OFFLINE=1 blood test
        touch $out
      '';
    };
}
