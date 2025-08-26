#!/usr/bin/env lua

-- Vimmacs Keybinding Synchronization Script
-- Reads unified-keybindings.toml and generates editor-specific configurations

local toml = require('toml')  -- Requires lua-toml library
local json = require('json')  -- For JSON output

-- Configuration paths
local CONFIG_DIR = "/home/ubuntu/src/repos/vimmacs/config"
local KEYBINDINGS_FILE = CONFIG_DIR .. "/unified-keybindings.toml"
local NVIM_CONFIG_DIR = CONFIG_DIR .. "/nvim"
local DOOM_CONFIG_DIR = CONFIG_DIR .. "/doom"

-- Load and parse keybindings configuration
local function load_keybindings()
    local file = io.open(KEYBINDINGS_FILE, "r")
    if not file then
        error("Could not open keybindings file: " .. KEYBINDINGS_FILE)
    end
    
    local content = file:read("*all")
    file:close()
    
    local success, result = pcall(toml.parse, content)
    if not success then
        error("Failed to parse TOML: " .. result)
    end
    
    return result
end

-- Generate NeoVim keybinding configuration
local function generate_nvim_keybindings(keybindings)
    local nvim_config = {}
    local categories = {}
    
    -- Process each keybinding
    for key, binding in pairs(keybindings) do
        if type(binding) == "table" and binding.nvim and binding.description then
            local category = binding.category or "misc"
            if not categories[category] then
                categories[category] = {}
            end
            
            table.insert(categories[category], {
                key = binding.nvim,
                description = binding.description,
                command = binding.command or nil,
                mode = binding.mode or "n"  -- Default to normal mode
            })
        end
    end
    
    -- Generate Lua configuration for NeoVim
    local lua_config = [[
-- Auto-generated NeoVim keybindings from unified configuration
-- DO NOT EDIT DIRECTLY - Edit unified-keybindings.toml instead

local keymap = vim.keymap.set
local opts = { noremap = true, silent = true }

-- Leader key configuration
vim.g.mapleader = " "
vim.g.maplocalleader = " "

]]
    
    for category, bindings in pairs(categories) do
        lua_config = lua_config .. "-- " .. category:upper() .. " KEYBINDINGS\n"
        
        for _, binding in ipairs(bindings) do
            if binding.command then
                lua_config = lua_config .. string.format(
                    'keymap("%s", "%s", "%s", { desc = "%s" })\n',
                    binding.mode,
                    binding.key,
                    binding.command,
                    binding.description
                )
            else
                lua_config = lua_config .. string.format(
                    '-- %s: %s (command not specified)\n',
                    binding.key,
                    binding.description
                )
            end
        end
        
        lua_config = lua_config .. "\n"
    end
    
    return lua_config
end

-- Generate Doom Emacs keybinding configuration
local function generate_doom_keybindings(keybindings)
    local categories = {}
    
    -- Process each keybinding
    for key, binding in pairs(keybindings) do
        if type(binding) == "table" and binding.emacs and binding.description then
            local category = binding.category or "misc"
            if not categories[category] then
                categories[category] = {}
            end
            
            table.insert(categories[category], {
                key = binding.emacs,
                description = binding.description,
                command = binding.command or nil
            })
        end
    end
    
    -- Generate Elisp configuration for Doom Emacs
    local elisp_config = [[
;;; keybindings.el --- Auto-generated Doom Emacs keybindings -*- lexical-binding: t; -*-
;;; DO NOT EDIT DIRECTLY - Edit unified-keybindings.toml instead

;;; Commentary:
;; This file contains auto-generated keybindings synchronized with NeoVim
;; for a consistent Vimmacs experience.

;;; Code:

]]
    
    for category, bindings in pairs(categories) do
        elisp_config = elisp_config .. ";; " .. category:upper() .. " KEYBINDINGS\n"
        elisp_config = elisp_config .. "(map! :leader\n"
        
        for _, binding in ipairs(bindings) do
            -- Convert space-prefixed bindings to proper format
            local key = binding.key:gsub("^SPC ", "")
            
            if binding.command then
                elisp_config = elisp_config .. string.format(
                    '      :desc "%s" "%s" #\'%s\n',
                    binding.description,
                    key,
                    binding.command
                )
            else
                elisp_config = elisp_config .. string.format(
                    '      ;; "%s" ;; %s (command not specified)\n',
                    key,
                    binding.description
                )
            end
        end
        
        elisp_config = elisp_config .. "      )\n\n"
    end
    
    elisp_config = elisp_config .. "\n(provide 'keybindings)\n;;; keybindings.el ends here\n"
    
    return elisp_config
end

-- Write configuration to file
local function write_file(filename, content)
    local file = io.open(filename, "w")
    if not file then
        error("Could not open file for writing: " .. filename)
    end
    
    file:write(content)
    file:close()
    
    print("Generated: " .. filename)
end

-- Main execution
local function main()
    print("Vimmacs Keybinding Synchronization")
    print("==================================")
    
    -- Load keybindings
    print("Loading keybindings from: " .. KEYBINDINGS_FILE)
    local keybindings = load_keybindings()
    
    -- Generate NeoVim configuration
    print("Generating NeoVim keybindings...")
    local nvim_config = generate_nvim_keybindings(keybindings)
    write_file(NVIM_CONFIG_DIR .. "/lua/keybindings.lua", nvim_config)
    
    -- Generate Doom Emacs configuration
    print("Generating Doom Emacs keybindings...")
    local doom_config = generate_doom_keybindings(keybindings)
    write_file(DOOM_CONFIG_DIR .. "/keybindings.el", doom_config)
    
    -- Generate summary report
    local summary = {
        total_bindings = 0,
        categories = {},
        nvim_bindings = 0,
        emacs_bindings = 0
    }
    
    for key, binding in pairs(keybindings) do
        if type(binding) == "table" and binding.description then
            summary.total_bindings = summary.total_bindings + 1
            
            local category = binding.category or "misc"
            summary.categories[category] = (summary.categories[category] or 0) + 1
            
            if binding.nvim then
                summary.nvim_bindings = summary.nvim_bindings + 1
            end
            if binding.emacs then
                summary.emacs_bindings = summary.emacs_bindings + 1
            end
        end
    end
    
    print("\nSummary:")
    print("--------")
    print("Total keybindings: " .. summary.total_bindings)
    print("NeoVim bindings: " .. summary.nvim_bindings)
    print("Emacs bindings: " .. summary.emacs_bindings)
    print("\nCategories:")
    for category, count in pairs(summary.categories) do
        print("  " .. category .. ": " .. count)
    end
    
    print("\nKeybinding synchronization completed successfully!")
    print("Don't forget to restart your editors or reload configurations.")
end

-- Error handling wrapper
local function safe_main()
    local success, error_msg = pcall(main)
    if not success then
        print("ERROR: " .. error_msg)
        os.exit(1)
    end
end

-- Run if called directly
if arg and arg[0]:match("sync%-keybindings%.lua$") then
    safe_main()
end

return {
    load_keybindings = load_keybindings,
    generate_nvim_keybindings = generate_nvim_keybindings,
    generate_doom_keybindings = generate_doom_keybindings,
    main = main
}