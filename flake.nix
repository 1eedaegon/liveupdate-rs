{
  description = "liveupdate-rs Android Rust development environment";

  inputs = {
    # This branch still supports Intel macOS, which is the current development host.
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-26.05-darwin";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, flake-utils, rust-overlay, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };
        rustToolchain = pkgs.rust-bin.stable."1.96.0".minimal.override {
          extensions = [ "clippy" "llvm-tools-preview" "rust-src" "rustfmt" ];
          targets = [
            # Galaxy S23 and current physical Android devices.
            "aarch64-linux-android"
            # Android Studio phone emulators on this Intel macOS host and CI.
            "x86_64-linux-android"
            # Watches with a 32-bit userspace, as the Galaxy Watch4.
            "armv7-linux-androideabi"
          ];
        };
        # The Android Gradle plugin 9.5 needs Gradle 9.6 or later; this branch of nixpkgs has 9.4.1.
        gradle = (pkgs.gradle-packages.mkGradle {
          version = "9.9.3";
          hash = "sha256-TyE1t0HycqzIjBaKUiAqCmP87uDNYe51PaeWlM0rHks=";
          defaultJava = pkgs.jdk21;
        }).wrapped;
      in
      {
        devShells.default = pkgs.mkShell {
          packages = [ gradle ] ++ (with pkgs; [
            cargo-deny
            cargo-llvm-cov
            cargo-mutants
            cargo-ndk
            jdk21
            rustToolchain
          ]);

          shellHook = ''
            export JAVA_HOME="${pkgs.jdk21}"

            if [ -z "''${ANDROID_HOME:-}" ] && [ -d "$HOME/Library/Android/sdk" ]; then
              export ANDROID_HOME="$HOME/Library/Android/sdk"
            elif [ -z "''${ANDROID_HOME:-}" ] && [ -d "$HOME/Android/Sdk" ]; then
              export ANDROID_HOME="$HOME/Android/Sdk"
            fi

            if [ -n "''${ANDROID_HOME:-}" ]; then
              export ANDROID_SDK_ROOT="$ANDROID_HOME"
              export PATH="$ANDROID_HOME/platform-tools:$PATH"

              android_ndk="$ANDROID_HOME/ndk/30.0.16248370"
              if [ -d "$android_ndk" ]; then
                export ANDROID_NDK_HOME="$android_ndk"
                export ANDROID_NDK_ROOT="$android_ndk"
              fi
              unset android_ndk
            fi

            # The repository's hooks format a commit and check a push, as CI does; a path set otherwise is kept.
            if [ -d .githooks ] && [ -z "$(git config --local core.hooksPath 2>/dev/null)" ]; then
              git config --local core.hooksPath .githooks
            fi

            echo "liveupdate-rs dev shell: $(rustc --version) · $(cargo ndk --version)"
            echo "Run: ./scripts/check-android-env.sh"
          '';
        };
      });
}
