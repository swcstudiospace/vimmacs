-- Auto-generated theme configuration synchronized across editors
-- Theme: catppuccin-mocha
-- Font size: 14

-- Set the colorscheme
vim.cmd('colorscheme catppuccin-mocha')

-- Font configuration
vim.opt.guifont = "JetBrains Mono:h14"

-- Unified UI settings for consistent experience
vim.opt.number = true
vim.opt.relativenumber = true
vim.opt.signcolumn = "yes"
vim.opt.cursorline = true
vim.opt.termguicolors = true

-- Split layout preferences
vim.opt.splitbelow = true
vim.opt.splitright = true

-- Consistent sidebar and terminal behavior
vim.opt.foldcolumn = "1"
vim.opt.foldlevel = 99
vim.opt.foldlevelstart = 99
vim.opt.foldenable = true

-- Status line and UI consistency
vim.opt.laststatus = 2
vim.opt.showmode = false
vim.opt.showcmd = true
vim.opt.ruler = true

-- Window and buffer management
vim.opt.winwidth = 30
vim.opt.winminwidth = 10
vim.opt.equalalways = false

-- Consistent indentation and formatting
vim.opt.smartindent = true
vim.opt.breakindent = true
vim.opt.linebreak = true

-- Search and completion UI
vim.opt.inccommand = "split"
vim.opt.ignorecase = true
vim.opt.smartcase = true
vim.opt.gdefault = true

-- Diagnostic display consistency
vim.diagnostic.config({
  virtual_text = {
    prefix = "●",
  },
  signs = true,
  update_in_insert = false,
  underline = true,
  severity_sort = true,
  float = {
    border = "rounded",
    source = "always",
    header = "",
    prefix = "",
  },
})

-- LSP hover and signature help styling
vim.lsp.handlers["textDocument/hover"] = vim.lsp.with(vim.lsp.handlers.hover, {
  border = "rounded",
})

vim.lsp.handlers["textDocument/signatureHelp"] = vim.lsp.with(vim.lsp.handlers.signature_help, {
  border = "rounded",
})

-- Consistent telescope appearance
if pcall(require, "telescope") then
  require("telescope").setup({
    defaults = {
      prompt_prefix = "  ",
      selection_caret = "  ",
      entry_prefix = "  ",
      initial_mode = "insert",
      selection_strategy = "reset",
      sorting_strategy = "ascending",
      layout_strategy = "horizontal",
      layout_config = {
        horizontal = {
          prompt_position = "top",
          preview_width = 0.55,
          results_width = 0.8,
        },
        vertical = {
          mirror = false,
        },
        width = 0.87,
        height = 0.80,
        preview_cutoff = 120,
      },
      file_sorter = require("telescope.sorters").get_fuzzy_file,
      generic_sorter = require("telescope.sorters").get_generic_fuzzy_sorter,
      winblend = 0,
      border = {},
      borderchars = { "─", "│", "─", "│", "╭", "╮", "╯", "╰" },
      color_devicons = true,
      use_less = true,
      path_display = {},
      set_env = { ["COLORTERM"] = "truecolor" },
    },
  })
end

-- Consistent file tree appearance (nvim-tree)
if pcall(require, "nvim-tree") then
  require("nvim-tree").setup({
    view = {
      width = 30,
      side = "left",
      preserve_window_proportions = false,
      number = false,
      relativenumber = false,
      signcolumn = "yes",
    },
    renderer = {
      group_empty = true,
      icons = {
        webdev_colors = true,
        git_placement = "after",
        padding = " ",
        symlink_arrow = " ➛ ",
        show = {
          file = true,
          folder = true,
          folder_arrow = true,
          git = true,
        },
      },
    },
  })
end

-- Terminal integration
if vim.fn.exists(":ToggleTerm") > 0 then
  require("toggleterm").setup({
    size = 20,
    open_mapping = [[<leader>tt]],
    hide_numbers = true,
    shade_filetypes = {},
    shade_terminals = true,
    shading_factor = 2,
    start_in_insert = true,
    insert_mappings = true,
    persist_size = true,
    direction = "float",
    close_on_exit = true,
    shell = vim.o.shell,
    float_opts = {
      border = "curved",
      winblend = 0,
      highlights = {
        border = "Normal",
        background = "Normal",
      },
    },
  })
end