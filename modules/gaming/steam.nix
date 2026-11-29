{ pkgs, inputs, ... }:

{
  # ─────────────────────────────────────────────
  # Steam Configuration
  # ─────────────────────────────────────────────

  programs.steam = {
    enable = true;

    # Steam Millennium
    # package = pkgs.millennium-steam;

    remotePlay.openFirewall = true;
    dedicatedServer.openFirewall = true;
  };
}