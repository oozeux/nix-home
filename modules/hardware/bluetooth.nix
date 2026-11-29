{ ... }:

{
  # ─────────────────────────────────────────────
  # Bluetooth
  # ─────────────────────────────────────────────
  hardware.bluetooth = {
      enable = true;
      powerOnBoot = true;
      settings = {
        General = {
          Enable = "Source,Sink,Media,Socket";
          Experimental = true; # Ayuda con adaptadores caprichosos
        };
      };
    };

  services.blueman.enable = true;
  
  hardware.enableAllFirmware = true;
}
