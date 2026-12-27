"""Toolkit capture entry. Run only against a disposable Renode image."""
import os


def run(ctl, outdir):
    failures = 0
    for name, keys in [("try", ()), ("sigma", ("Right",)), ("math", ("F1",)),
                       ("sony", ("F4", "Left", "Down", "Right")),
                       ("solve", ("Left", "F2", "Right"))]:
        for key in keys:
            ctl.timed_key(key, after=1.0)
        if not ctl.try_screenshot(os.path.join(outdir, name + ".png")):
            failures += 1
    return failures
