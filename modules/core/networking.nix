{ config, pkgs, ... }:

{
  
  # ─────────────────────────────────────────────
  # Network
  # ─────────────────────────────────────────────

  networking.hostName = "nixos";

  networking.networkmanager.enable = true;

  #  networking.firewall = {
  #   # allowedTCPPorts = [
  #   #   25565
  #   # ];
  #   # allowedUDPPorts = [
  #   #   49983
  #   #   50509
  #   # ];
  # };
}
