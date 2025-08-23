#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
UTF-8 Support Test for Unic0rn Terminal
Tests emoji, unicode characters, and various languages
"""
import sys
import unic0rn

@unic0rn.app(
    name="UTF-8 Demo 🦄",
    author="UNIC0RN",
    version="1.0.0",
    description="UTF-8 and Unicode support demonstration",
)
def main():
    print("🦄 UNIC0RN UTF-8 & Unicode Test Suite 🚀")
    print("=" * 50)
    
    # Emoji test
    print("\n📱 Emoji Support:")
    print("  🎮 Gaming: 🎯🎲🃏🎰")
    print("  💻 Tech: 🖥️⌨️🖱️💾💿📀")
    print("  🌈 Colors: 🔴🟠🟡🟢🔵🟣")
    print("  ✨ Effects: 💫⭐🌟✨🎆🎇")
    
    # Box drawing characters
    print("\n📦 Box Drawing:")
    print("  ╔════════════════════╗")
    print("  ║  CYBER TERMINAL    ║")
    print("  ╠════════════════════╣")
    print("  ║  ▶ System Online   ║")
    print("  ║  ▶ Matrix Active   ║")
    print("  ╚════════════════════╝")
    
    # Unicode blocks and symbols
    print("\n🔷 Unicode Blocks:")
    print("  ░░░░░ 25%")
    print("  ▒▒▒▒▒ 50%")
    print("  ▓▓▓▓▓ 75%")
    print("  █████ 100%")
    
    # Arrows and symbols
    print("\n➤ Arrows & Symbols:")
    print("  Navigation: ← ↑ → ↓ ↔ ↕")
    print("  Chevrons: ‹ › « » ⟨ ⟩")
    print("  Math: ∞ ≈ ≠ ≤ ≥ ± × ÷")
    print("  Misc: ☢ ☣ ⚡ ⚠ ⛔ ✓ ✗")
    
    # Multi-language test
    print("\n🌍 International:")
    print("  English: Hello, World!")
    print("  中文: 你好，世界！")
    print("  日本語: こんにちは、世界！")
    print("  한국어: 안녕하세요, 세계!")
    print("  Русский: Привет, мир!")
    print("  العربية: مرحبا بالعالم!")
    print("  עברית: שלום עולם!")
    print("  Ελληνικά: Γεια σου κόσμε!")
    
    # ASCII Art with UTF-8
    print("\n🎨 UTF-8 Art:")
    print("  ╔═══════════════════════════╗")
    print("  ║  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄  ║")
    print("  ║  ████▀▀▀█████▀▀▀▀▀▀▀████  ║")
    print("  ║  ████▄▄▄█████ CYBER ████  ║")
    print("  ║  ████▀▀▀█████▄▄▄▄▄▄▄████  ║")
    print("  ║  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀  ║")
    print("  ╚═══════════════════════════╝")
    
    # Special characters
    print("\n✨ Special Characters:")
    print(f"  Currency: $ € £ ¥ ₹ ₽ ¢")
    print(f"  Fractions: ½ ⅓ ¼ ⅕ ⅙ ⅐ ⅛")
    print(f"  Music: ♩ ♪ ♫ ♬ ♭ ♮ ♯")
    print(f"  Cards: ♠ ♣ ♥ ♦ 🂡 🂱 🃁 🃑")
    
    print("\n" + "=" * 50)
    print("✅ UTF-8 Test Complete! 🎉")

if __name__ == "__main__":
    main()