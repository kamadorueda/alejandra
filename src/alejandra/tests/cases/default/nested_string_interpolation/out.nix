''
  dream2nix.makeOutputs {
    source = ./dream-lock.json;
    ${lib.optionalString (dreamLock.sources."${defaultPackage}"."${defaultPackageVersion}".type == "unknown") ''
      sourceOverrides = oldSources: {
          "${defaultPackage}"."${defaultPackageVersion}" = ./${sourcePathRelative};
        };
    ''}
  }
''
