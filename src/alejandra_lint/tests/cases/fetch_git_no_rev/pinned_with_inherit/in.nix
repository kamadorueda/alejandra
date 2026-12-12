{ rev }: builtins.fetchGit { url = "https://x/r.git"; inherit rev; }
