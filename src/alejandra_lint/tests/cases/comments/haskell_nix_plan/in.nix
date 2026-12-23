{
  pkgs = hackage: {
    packages.base.revision = hackage.base."4.18.2.0".revisions.default;
  };
  extras = hackage: {packages = {};};
  modules = [
    ({lib, ...}: {packages = {};})
  ];
}
