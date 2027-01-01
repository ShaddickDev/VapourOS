(author "antigravity")
(why "Starter app")

(mount Std)

(add
  (module App
    (fn (program) main
      (doc "Entry point.")
      ((_args (Std.Array String))) (returns Std.Exit) (effects) (errors)
      Std.Exit.Success)

    (test "starter smoke test"
      (#expect (== (main []) Std.Exit.Success)))))
