{

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
    let
      pkgs = import nixpkgs { inherit system; };
    in
    {
      devShells.default = pkgs.mkShell {
      packages = with pkgs; [
        git
        cargo
        rustc
        gcc
        rust-analyzer
        rustfmt
        clippy
        vulkan-loader
        vulkan-headers
        vulkan-validation-layers
        vulkan-tools
        glslang
        pkg-config
        wayland
        libxkbcommon
        ];
      };
    });
}
