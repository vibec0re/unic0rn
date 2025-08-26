#!/usr/bin/env python3
import time
import random
import unic0rn

@unic0rn.app(name="AutoRestartTest", auto_restart=True)
def main():
    print("🔄 AUTO-RESTART TEST APP STARTED!")
    print(f"This app will run for 5 seconds then exit...")

    for i in range(5):
        print(f"⏱️ Second {i+1}/5")
        time.sleep(1)

    # Randomly exit with success or failure
    exit_code = random.choice([0, 0, 1])  # 66% chance of success
    if exit_code == 0:
        print("✅ Exiting successfully (code 0)")
    else:
        print("❌ Exiting with error (code 1)")
        
    exit(exit_code)