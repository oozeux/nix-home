{
  description = "NixOS configuration";

  inputs = {
    # ==========================================================================
    # NIXPKGS
    # ==========================================================================
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

    nixpkgs-unstable.url = "github:NixOS/nixpkgs/nixos-unstable";

    # ==========================================================================
    # MILLENNIUM
    # ==========================================================================
    # millennium = {
    #  url = "github:SteamClientHomebrew/Millennium?dir=packages/nix";
    #   inputs.nixpkgs.follows = "nixpkgs";
    # };

    # ==========================================================================
    # TwintailLauncher
    # ==========================================================================
    twintaillauncher = {
      url = "github:axioncs/twintaillauncher-flake";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # ==========================================================================
    # PRISM LAUNCHER
    # ==========================================================================
    prismlauncher = {
      url = "github:PrismLauncher/PrismLauncher";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # ==========================================================================
    # Sonora
    # ==========================================================================
    sonora.url = "github:sonorahq/sonora";

    # ==========================================================================
    # HYPRLAND
    # ==========================================================================
    # hyprnix.url = "github:hyprwm/hyprnix";
    hyprland.url = "github:hyprwm/Hyprland";

    # ==========================================================================
    # QUICKSHELL
    # ==========================================================================
    quickshell = {
      url = "git+https://git.outfoxxed.me/outfoxxed/quickshell";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    
    # ==========================================================================
    # OozeLogin
    # ==========================================================================
    oozelogin = {
      url = "github:oozeux/oozelogin";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    # ==========================================================================
    # MANGOWM
    # ==========================================================================
    #  mangowm = {
    #    url = "github:mangowm/mango";
    #    inputs.nixpkgs.follows = "nixpkgs-unstable";
    # };

    # ==========================================================================
    # UMBRIEL
    # ==========================================================================
    # umbriel = {
    #   url = "github:noctalia-dev/umbriel";
    #   inputs.nixpkgs.follows = "nixpkgs";
    # };

  };

    # ==========================================================================

  outputs = { self, nixpkgs, nixpkgs-unstable, ... }@inputs: {
    nixosConfigurations.nixos = nixpkgs.lib.nixosSystem {
      specialArgs = {
        inherit inputs;
        
        pkgsUnstable = nixpkgs-unstable.legacyPackages.x86_64-linux;
      };

      modules = [
        #{
        #  nixpkgs.hostPlatform = "x86_64-linux";
        #  nixpkgs.overlays = [
        #    inputs.millennium.overlays.default
        #  ];
        #}
        ./configuration.nix
      ];
    };
  };
}
