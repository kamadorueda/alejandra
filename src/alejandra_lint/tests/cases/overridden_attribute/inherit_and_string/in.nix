{ x }: { inherit x; "b" = 2; } // { x = 1; b = 3; }
