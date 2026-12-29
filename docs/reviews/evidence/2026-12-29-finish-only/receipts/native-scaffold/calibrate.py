"""A native-check --steps file that captures an untouched window for calibrating
physical coordinates. Not a behavior test: run using the same flags as the
future case, record coordinates from the screenshot for each revision and
viewport. No writing to project and no synthetic remote input.
"""
def run(check):
    check.step("record-calibration")
    check.capture("calibrate")
