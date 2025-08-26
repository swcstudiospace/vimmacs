#!/usr/bin/env python3
"""
Vimmacs Keybinding Synchronization Script
Reads unified-keybindings.toml and generates editor-specific configurations
"""

import os
import re
from pathlib import Path
from typing import Dict, Any

# Configuration paths
CONFIG_DIR = Path("/home/ubuntu/src/repos/vimmacs/config")
KEYBINDINGS_FILE = CONFIG_DIR / "unified-keybindings.toml"
NVIM_CONFIG_DIR = CONFIG_DIR / "nvim"
DOOM_CONFIG_DIR = CONFIG_DIR / "doom"

def parse_toml_basic(content: str) -> Dict[str, Any]:
    """Basic TOML parser for our specific format"""
    result = {}
    current_section = None
    
    for line in content.split('\n'):
        line = line.strip()
        
        # Skip comments and empty lines
        if not line or line.startswith('#'):
            continue
            
        # Section header
        if line.startswith('[') and line.endswith(']'):
            current_section = line[1:-1]
            if current_section not in result:
                result[current_section] = {}
            continue
            
        # Key-value pair
        if '=' in line and current_section:
            key, value = line.split('=', 1)
            key = key.strip()
            value = value.strip().strip('"\'')
            result[current_section][key] = value
    
    return result

def load_keybindings() -> Dict[str, Any]:
    """Load and parse keybindings configuration"""
    try:
        with open(KEYBINDINGS_FILE, 'r') as f:
            content = f.read()
        return parse_toml_basic(content)
    except Exception as e:
        raise Exception(f"Could not load keybindings file: {e}")

def generate_nvim_keybindings(keybindings: Dict[str, Any]) -> str:
    """Generate NeoVim keybinding configuration"""
    categories = {}
    
    # Process each keybinding
    for section, binding in keybindings.items():
        if section == "meta":
            continue
            
        if isinstance(binding, dict) and 'nvim' in binding and 'description' in binding:
            category = binding.get('category', 'misc')
            if category not in categories:
                categories[category] = []
                
            categories[category].append({
                'key': binding['nvim'],
                'description': binding['description'],
                'command': binding.get('command'),
                'mode': binding.get('mode', 'n')  # Default to normal mode
            })
    
    # Generate Lua configuration for NeoVim
    lua_config = '''-- Auto-generated NeoVim keybindings from unified configuration
-- DO NOT EDIT DIRECTLY - Edit unified-keybindings.toml instead

local keymap = vim.keymap.set
local opts = { noremap = true, silent = true }

-- Leader key configuration
vim.g.mapleader = " "
vim.g.maplocalleader = " "

'''
    
    for category, bindings in categories.items():
        lua_config += f"-- {category.upper()} KEYBINDINGS\n"
        
        for binding in bindings:
            if binding['command']:
                lua_config += f'keymap("{binding["mode"]}", "{binding["key"]}", "{binding["command"]}", {{ desc = "{binding["description"]}" }})\n'
            else:
                lua_config += f'-- {binding["key"]}: {binding["description"]} (command not specified)\n'
        
        lua_config += "\n"
    
    return lua_config

def generate_doom_keybindings(keybindings: Dict[str, Any]) -> str:
    """Generate Doom Emacs keybinding configuration"""
    categories = {}
    
    # Process each keybinding
    for section, binding in keybindings.items():
        if section == "meta":
            continue
            
        if isinstance(binding, dict) and 'emacs' in binding and 'description' in binding:
            category = binding.get('category', 'misc')
            if category not in categories:
                categories[category] = []
                
            categories[category].append({
                'key': binding['emacs'],
                'description': binding['description'],
                'command': binding.get('command')
            })
    
    # Generate Elisp configuration for Doom Emacs
    elisp_config = ''';;; keybindings.el --- Auto-generated Doom Emacs keybindings -*- lexical-binding: t; -*-
;;; DO NOT EDIT DIRECTLY - Edit unified-keybindings.toml instead

;;; Commentary:
;; This file contains auto-generated keybindings synchronized with NeoVim
;; for a consistent Vimmacs experience.

;;; Code:

'''
    
    for category, bindings in categories.items():
        elisp_config += f";; {category.upper()} KEYBINDINGS\n"
        elisp_config += "(map! :leader\n"
        
        for binding in bindings:
            # Convert space-prefixed bindings to proper format
            key = binding['key'].replace("SPC ", "")
            
            if binding['command']:
                elisp_config += f'      :desc "{binding["description"]}" "{key}" #\'{binding["command"]}\n'
            else:
                elisp_config += f'      ;; "{key}" ;; {binding["description"]} (command not specified)\n'
        
        elisp_config += "      )\n\n"
    
    elisp_config += "\n(provide 'keybindings)\n;;; keybindings.el ends here\n"
    
    return elisp_config

def write_file(filename: str, content: str) -> None:
    """Write configuration to file"""
    try:
        with open(filename, 'w') as f:
            f.write(content)
        print(f"Generated: {filename}")
    except Exception as e:
        raise Exception(f"Could not write file {filename}: {e}")

def main():
    """Main execution"""
    print("Vimmacs Keybinding Synchronization")
    print("==================================")
    
    # Load keybindings
    print(f"Loading keybindings from: {KEYBINDINGS_FILE}")
    keybindings = load_keybindings()
    
    # Ensure output directories exist
    (NVIM_CONFIG_DIR / "lua").mkdir(parents=True, exist_ok=True)
    DOOM_CONFIG_DIR.mkdir(parents=True, exist_ok=True)
    
    # Generate NeoVim configuration
    print("Generating NeoVim keybindings...")
    nvim_config = generate_nvim_keybindings(keybindings)
    write_file(str(NVIM_CONFIG_DIR / "lua" / "keybindings.lua"), nvim_config)
    
    # Generate Doom Emacs configuration
    print("Generating Doom Emacs keybindings...")
    doom_config = generate_doom_keybindings(keybindings)
    write_file(str(DOOM_CONFIG_DIR / "keybindings.el"), doom_config)
    
    # Generate summary report
    summary = {
        'total_bindings': 0,
        'categories': {},
        'nvim_bindings': 0,
        'emacs_bindings': 0
    }
    
    for section, binding in keybindings.items():
        if section == "meta":
            continue
            
        if isinstance(binding, dict) and 'description' in binding:
            summary['total_bindings'] += 1
            
            category = binding.get('category', 'misc')
            summary['categories'][category] = summary['categories'].get(category, 0) + 1
            
            if 'nvim' in binding:
                summary['nvim_bindings'] += 1
            if 'emacs' in binding:
                summary['emacs_bindings'] += 1
    
    print("\nSummary:")
    print("--------")
    print(f"Total keybindings: {summary['total_bindings']}")
    print(f"NeoVim bindings: {summary['nvim_bindings']}")
    print(f"Emacs bindings: {summary['emacs_bindings']}")
    print("\nCategories:")
    for category, count in summary['categories'].items():
        print(f"  {category}: {count}")
    
    print("\nKeybinding synchronization completed successfully!")
    print("Don't forget to restart your editors or reload configurations.")

if __name__ == "__main__":
    main()