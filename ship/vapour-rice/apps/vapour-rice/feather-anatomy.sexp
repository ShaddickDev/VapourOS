(author "antigravity")
(why "Canonical avian feather and phoenix wing anatomy constants and helpers in Ship")

(mount Std)

(add
  (module FeatherAnatomy
    (fn primary_count
      (doc "Number of primary remiges per wing (manus-anchored).")
      () (returns Int) (effects) (errors)
      10)

    (fn secondary_count
      (doc "Number of secondary remiges per wing (ulna-anchored lift airfoil).")
      () (returns Int) (effects) (errors)
      12)

    (fn tertial_count
      (doc "Number of tertial remiges per wing (humerus-anchored body bridge).")
      () (returns Int) (effects) (errors)
      4)

    (fn alula_count
      (doc "Number of alula thumb feathers on the leading wrist edge.")
      () (returns Int) (effects) (errors)
      3)

    (fn covert_count
      (doc "Number of layered upperwing covert shingles per wing.")
      () (returns Int) (effects) (errors)
      18)

    (fn rectrix_count
      (doc "Total tail rectrices (central pair form phoenix streamers).")
      () (returns Int) (effects) (errors)
      12)

    (fn total_wing_feathers
      (doc "Total feathers on one articulated phoenix wing.")
      () (returns Int) (effects) (errors)
      (+ (+ (+ (+ (primary_count) (secondary_count)) (tertial_count)) (alula_count)) (covert_count)))

    (fn total_phoenix_feathers
      (doc "Total simulated feathers across both wings and tail.")
      () (returns Int) (effects) (errors)
      (+ (* (total_wing_feathers) 2) (rectrix_count)))

    (fn primary_emargination_permille
      (doc "Leading-vane emargination (0..=1000) for primary index 0..=9.")
      ((idx Int)) (returns Int) (effects) (errors)
      (if (< idx 6) 0
        (if (== idx 6) 220
          (if (== idx 7) 420
            (if (== idx 8) 560 640)))))

    (test "feather counts match Blood and Rust kernels"
      (#expect (== (total_wing_feathers) 47)))

    (test "full phoenix total equals 106 feathers"
      (#expect (== (total_phoenix_feathers) 106)))

    (test "outer primaries are emarginated while inner are smooth"
      (#expect (== (primary_emargination_permille 2) 0)))

    (test "P10 primary has maximum raptor-finger notch"
      (#expect (== (primary_emargination_permille 9) 640)))))
