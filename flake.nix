{
  description = "Mi NixOS";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";

    mangowm = {
      url = "github:mangowm/mango";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    home-manager = {
      url = "github:nix-community/home-manager/master";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    elephant = {
      url = "github:abenz1267/elephant";
      inputs.nixpkgs.follows = "nixpkgs";
    };

    walker = {
      url = "github:abenz1267/walker";
      inputs.nixpkgs.follows = "nixpkgs";
      inputs.elephant.follows = "elephant";
    };
  };

  outputs =
    {
      nixpkgs,
      home-manager,
      mangowm,
      walker,
      ...
    }@inputs:
    let
      inherit (nixpkgs) lib;

      settings = import ./settings/default.nix;
    in
    {
      nixosConfigurations.${settings.hostname} = lib.nixosSystem {
        system = "x86_64-linux";

        specialArgs = {
          inherit inputs settings;
        };

        modules = [
          ./configuration.nix

          home-manager.nixosModules.home-manager
          mangowm.nixosModules.mango

          {
            home-manager.sharedModules = [
              mangowm.hmModules.mango
              walker.homeManagerModules.default
            ];

            home-manager.extraSpecialArgs = {
              inherit inputs settings;
            };
          }
        ];
      };
    };
}
