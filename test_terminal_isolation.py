#!/usr/bin/env python3
"""Test script to verify terminal isolation between apps"""

import time
import sys

# Print a unique identifier for this app instance
instance_id = time.time()
print(f"🔵 Terminal Instance ID: {instance_id}")
print(f"📱 App: {sys.argv[0] if len(sys.argv) > 0 else 'unknown'}")
print("-" * 50)

# Interactive mode - accept input and echo with instance ID
print("Interactive mode - type 'exit' to quit")
while True:
    try:
        user_input = input(f"[{instance_id:.2f}]>>> ")
        if user_input.lower() == 'exit':
            print("👋 Goodbye!")
            break
        print(f"Echo: {user_input}")
    except EOFError:
        print("\n📴 EOF received, exiting...")
        break
    except KeyboardInterrupt:
        print("\n⛔ Interrupted, exiting...")
        break