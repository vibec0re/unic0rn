#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Debug encoding issues
"""
import sys
import unic0rn

@unic0rn.app(
    name="Encoding Debug",
    author="UNIC0RN",
    version="1.0.0",
    description="Debug encoding",
)
def main():
    # Check encoding
    print(f"sys.stdout.encoding: {sys.stdout.encoding}")
    print(f"sys.stderr.encoding: {sys.stderr.encoding}")
    print(f"sys.stdin.encoding: {sys.stdin.encoding}")
    
    # Test single UTF-8 character
    print("Single emoji test:")
    print("A")  # ASCII
    sys.stdout.flush()
    print("🦄")  # Emoji (4 bytes in UTF-8)
    sys.stdout.flush()
    
    # Test bytes directly
    print("\nDirect bytes test:")
    test_str = "UTF-8: 🦄"
    print(f"String: {test_str}")
    print(f"Bytes: {test_str.encode('utf-8')}")
    print(f"Hex: {test_str.encode('utf-8').hex()}")
    
    # Test if it's terminal that's broken
    print("\nByte by byte:")
    for char in "A🦄B":
        print(f"Char: {char} -> Bytes: {char.encode('utf-8')}")
        sys.stdout.flush()

if __name__ == "__main__":
    main()