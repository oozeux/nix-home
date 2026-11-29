{ config, pkgs, inputs, ... }:

{
  imports = [
    ./hardware-configuration.nix
    ./modules

    # ───────────────────────────────────────────
    # GPU
    # ───────────────────────────────────────────

    ./modules/hardware/gpu/nvidia.nix
    #./modules/hardware/gpu/amdgpu.nix
  ];
}
