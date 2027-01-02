(author "antigravity")
(why "Native, Plymouth-independent vpr-boot / vpr-splash theme manager constants and reveal math in Ship")

(mount Std)

(add
  (module VprBootTheme
    (fn iso_plates_dir
      (doc "Canonical directory holding real VapourOS theme background plates on the ISO.")
      () (returns String) (effects) (errors)
      "/usr/share/vapour/plates")

    (fn splash_themes_dir
      (doc "Canonical directory holding native vpr-splash themes (independent of Plymouth).")
      () (returns String) (effects) (errors)
      "/usr/share/vapour/boot/themes")

    (fn initial_veil_permille
      (doc "Initial cubic ease-out veil opacity in permille (550 = 0.55).")
      () (returns Int) (effects) (errors)
      550)

    (fn emblem_fade_start_permille
      (doc "Progress threshold in permille (720 = 0.72) when the phoenix emblem begins fading out.")
      () (returns Int) (effects) (errors)
      720)

    (fn stage_count
      (doc "Total stages in the vpr-boot -> LUKS unlock -> vpr-splash reveal -> Desktop handoff.")
      () (returns Int) (effects) (errors)
      4)

    (fn clamp_progress_permille
      (doc "Clamps boot reveal progress to 0..=1000 permille (single-pass, never loops).")
      ((progress Int)) (returns Int) (effects) (errors)
      (if (< progress 0) 0
        (if (> progress 1000) 1000 progress)))

    (fn cube
      (doc "Returns x^3 for integer permille easing.")
      ((x Int)) (returns Int) (effects) (errors)
      (* (* x x) x))

    (fn veil_opacity_from_clamped
      (doc "Helper computing cubic ease-out veil opacity from a clamped 0..=1000 progress value.")
      ((p Int)) (returns Int) (effects) (errors)
      (/ (* (initial_veil_permille) (cube (- 1000 p))) 1000000000))

    (fn veil_opacity_permille
      (doc "Cubic ease-out veil opacity (550 -> 0 permille). Matches Rust and Blood kernels.")
      ((progress Int)) (returns Int) (effects) (errors)
      (veil_opacity_from_clamped (clamp_progress_permille progress)))

    (fn emblem_fade_from_clamped
      (doc "Helper computing emblem opacity from a clamped 0..=1000 progress value.")
      ((p Int)) (returns Int) (effects) (errors)
      (if (<= p (emblem_fade_start_permille)) 1000
        (if (>= p 1000) 0
          (/ (* 1000 (cube (- 1000 p))) (cube (- 1000 (emblem_fade_start_permille)))))))

    (fn emblem_opacity_permille
      (doc "Emblem opacity (1000 until 720, then cubic ease-out to 0). Matches Rust and Blood kernels.")
      ((progress Int)) (returns Int) (effects) (errors)
      (emblem_fade_from_clamped (clamp_progress_permille progress)))

    (test "boot reveal starts at 550 permille veil and ends at 0"
      (#expect (== (veil_opacity_permille 0) 550)))

    (test "midpoint veil opacity matches Rust and Blood"
      (#expect (== (veil_opacity_permille 500) 68)))

    (test "veil opacity locks at 0 past completion"
      (#expect (== (veil_opacity_permille 1400) 0)))

    (test "emblem holds full opacity until 720 permille"
      (#expect (== (emblem_opacity_permille 720) 1000)))

    (test "emblem fades completely at 1000 permille"
      (#expect (== (emblem_opacity_permille 1000) 0)))

    (test "boot sequence has 4 canonical stages"
      (#expect (== (stage_count) 4)))))
