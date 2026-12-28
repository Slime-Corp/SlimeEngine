{
  description = "SlimeEngine development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    # Yuna, the compositor without a screen in which scripts/check.sh runs the windowed checks,
    # its seat taking a person's keys and pointer (ADR-0321). Built from its source on this
    # flake's nixpkgs, so that it draws with the shell's own Mesa and adds no second nixpkgs to
    # fetch, and with its own rust-overlay, so that it raises its toolchain apart from this
    # project's. Pinned by its revision, so that `nix flake update` leaves it; raised in a commit of
    # its own. CI keeps the build (.github/actions/nix-shell, ADR-0327).
    yuna = {
      url = "github:Slime-Corp/Yuna/0b0d52ee21455174be6e9ddec513cff44ad4184b";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      yuna,
      ...
    }:
    let
      # The development shell is for Linux on x86_64; on Windows, contributors use rustup
      # (CONTRIBUTING.md), and CI builds and tests there without Nix.
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
    in
    {
      devShells.${system} = rec {
        default = pkgs.mkShell {
          packages = [
            # The toolchain pinned in rust-toolchain.toml, the same one rustup users get.
            (pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml)
            pkgs.cargo-deny
            pkgs.lychee
            # Links the programs built for Linux, faster than rustc's own lld (ADR-0221).
            pkgs.mold
            # Times a program's start, from its process's launch to its exit after its first image
            # (ADR-0189).
            pkgs.hyperfine
            # Compresses a build for the web as servers send it, to weigh it against uwui's budget
            # (ADR-0181, ADR-0241).
            pkgs.brotli
            # Records a program's heap over its run, for scripts/resources.sh (ADR-0175, ADR-0193).
            pkgs.heaptrack
            # A compositor without a screen that takes virtual input, in which scripts/host-cost.py
            # measures uwui's desktop host (ADR-0307).
            pkgs.sway
            # The compositor without a screen in which scripts/check.sh runs the windowed checks,
            # on a seat that takes virtual input (ADR-0321), and scripts/start-times.sh,
            # scripts/resources.sh and scripts/input-to-present.sh measure; one of the series (scripts/compositors.sh, ADR-0337).
            yuna.packages.${system}.yuna
            # The service of screen readers on Linux, AT-SPI, on a session bus of D-Bus of its own,
            # and a client of it in Python, through which scripts/check.sh reads and uses the
            # `interface` example as a screen reader does (ADR-0146).
            pkgs.at-spi2-core
            pkgs.dbus
            # gdbus, which turns AT-SPI on.
            pkgs.glib
            (pkgs.python3.withPackages (python: [ python.pygobject3 ]))
          ];

          # Where the client of AT-SPI finds the types of AT-SPI, GLib and D-Bus, and the AT-SPI's
          # bus and registry, which are not on the path.
          GI_TYPELIB_PATH = pkgs.lib.makeSearchPath "lib/girepository-1.0" [
            pkgs.at-spi2-core
            pkgs.glib
            pkgs.gobject-introspection
          ];
          SLIME_AT_SPI = "${pkgs.at-spi2-core}";

          # winit (in slime-platform) and wgpu (in slime-gfx) open the windowing system's libraries
          # and the Vulkan loader at run time instead of linking them, fontique (in uwui)
          # fontconfig, which finds the system's fonts for a program that asks for them, and rfd (in
          # slime-platform) D-Bus's library, through which it asks the desktop's portal for a dialog
          # (ADR-0157). NixOS has no global library directory, so the dynamic loader has to be told
          # where they are.
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath [
            pkgs.wayland
            pkgs.libxkbcommon
            pkgs.libx11
            pkgs.libxcursor
            pkgs.libxi
            pkgs.libxcb
            pkgs.vulkan-loader
            pkgs.fontconfig
            pkgs.dbus.lib
          ];

          # The Vulkan driver of Mesa that renders on the CPU (lavapipe). scripts/check.sh points
          # the Vulkan loader at it (VK_DRIVER_FILES) so that GPU tests give the same results on
          # every machine and in CI, which has no GPU.
          SLIME_LAVAPIPE_ICD = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.x86_64.json";

          # Vulkan's validation layer, which hears the calls that the specification forbids:
          # scripts/check.sh and scripts/compositors.sh name its folder (VK_ADD_LAYER_PATH) to the
          # tests of what draws with Vulkan itself alone, uwui's canvas and its desktop host
          # (ADR-0400), since the engine's wgpu too turns it on wherever it finds it.
          SLIME_VULKAN_LAYERS = "${pkgs.vulkan-validation-layers}/share/vulkan/explicit_layer.d";

          # Mesa's EGL and glvnd's loader of it, which wgpu's GL backend opens at run time:
          # `scripts/check.sh gles` draws uwui's canvas with Mesa's GL on the CPU (llvmpipe), and
          # KWin and Mutter draw with it in `.#compositors`. Outside NixOS, as on CI's runners, the
          # loader finds no driver of nixpkgs' own; each script names it to its programs.
          SLIME_MESA_EGL = "${pkgs.mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
          SLIME_GLVND = "${pkgs.libglvnd}/lib";

          # mold links what is built for Linux, in this shell only, so that a contributor without
          # Nix still builds with rustc's own linker (ADR-0221). A `RUSTFLAGS` of one's own replaces
          # it.
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-C link-arg=-fuse-ld=mold";
        };

        # The default shell and the series of headless compositors that scripts/compositors.sh runs
        # the editor and the game in, kept apart so that the default shell does not grow (ADR-0195,
        # ADR-0240): `nix develop .#compositors`. CI's `compositors` workflow runs in it.
        compositors = default.overrideAttrs (shell: {
          nativeBuildInputs = shell.nativeBuildInputs ++ [
            # KDE's compositor and GNOME's, each run with a virtual output of its own.
            pkgs.kdePackages.kwin
            pkgs.mutter
            # An X server without a screen, and the tool that gives it input through XTest.
            pkgs.xvfb
            pkgs.xdotool
            # Lists the protocols that each Wayland compositor gives.
            pkgs.wayland-utils
            # libei's C library, through which scripts/compositor-input.py gives KWin and Mutter
            # their input.
            pkgs.libei
          ];
          LD_LIBRARY_PATH = "${shell.LD_LIBRARY_PATH}:${pkgs.lib.makeLibraryPath [ pkgs.libei ]}";
          # Tells scripts/compositors.sh that it runs in this shell.
          SLIME_COMPOSITORS = "1";
        });

        # The default shell and the browser in which uwui-render's tests of WebGPU run (ADR-0400),
        # kept apart so that the default shell does not grow: `nix develop .#web`, which
        # `scripts/check.sh web` enters by itself.
        web = default.overrideAttrs (shell: {
          nativeBuildInputs = shell.nativeBuildInputs ++ [
            # Gives a program built for the web its JavaScript, and runs its tests in the browser.
            # Of the version of the crate wasm-bindgen that Cargo.lock holds, or it refuses.
            pkgs.wasm-bindgen-cli_0_2_129
          ];
          CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUNNER = "wasm-bindgen-test-runner";
          # What drives the browser, crates/uwui-render/webdriver.json saying how it is started.
          # ChromeDriver looks for a browser named `chrome` beside itself, then for the system's
          # Google Chrome, and in PATH last: a Chrome of another version, as on GitHub's machines,
          # would be taken before this shell's Chromium, and refused. A copy, for a link would have
          # it look where the link leads.
          CHROMEDRIVER = "${
            pkgs.runCommand "chromedriver-beside-chromium" { } ''
              mkdir $out
              cp ${pkgs.lib.getExe pkgs.chromedriver} $out/chromedriver
              ln -s ${pkgs.lib.getExe pkgs.chromium} $out/chrome
            ''
          }/chromedriver";
          # The seconds that the runner gives to all of a file's tests. Its own 20 are too few on a
          # machine under load.
          WASM_BINDGEN_TEST_TIMEOUT = "300";
          # Tells scripts/check.sh that it runs in this shell.
          SLIME_WEB = "1";
        });
      };
    };
}
