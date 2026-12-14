-- Bootstrap lazy.nvim
local lazypath = vim.fn.stdpath("data") .. "/lazy/lazy.nvim"
local lazy_module = lazypath .. "/lua/lazy/init.lua"

if vim.fn.filereadable(lazy_module) == 0 then
  if vim.fn.isdirectory(lazypath) == 1 then
    error("lazy.nvim ist unvollständig. Verschiebe den Ordner und starte Neovim neu:\n" .. lazypath)
  end

  local output = vim.fn.system({
    "git",
    "clone",
    "--filter=blob:none",
    "--branch=stable",
    "https://github.com/folke/lazy.nvim.git",
    lazypath,
  })

  if vim.v.shell_error ~= 0 then
    error("Git-Clone von lazy.nvim fehlgeschlagen:\n" .. output)
  end
end
vim.opt.rtp:prepend(lazypath)


-- Leader-Taste (vor den Keymaps festlegen)
vim.g.mapleader = " "
vim.g.maplocalleader = " "

-- Darstellung
vim.opt.number = true
vim.opt.relativenumber = true
vim.opt.cursorline = true
vim.opt.signcolumn = "yes"
vim.opt.scrolloff = 8
vim.opt.wrap = false
vim.opt.undofile = true

-- Einrückung
vim.opt.expandtab = true
vim.opt.tabstop = 2
vim.opt.shiftwidth = 2
vim.opt.smartindent = true

-- Suche
vim.opt.ignorecase = true
vim.opt.smartcase = true
vim.opt.incsearch = true
vim.opt.hlsearch = true

-- System-Clipboard verwenden
vim.opt.clipboard = "unnamedplus"

-- Tastenkürzel
vim.keymap.set("n", "<leader>w", "<cmd>write<cr>", { desc = "Datei speichern" })
vim.keymap.set("n", "<leader>h", "<cmd>nohlsearch<cr>", { desc = "Suchmarkierung löschen" })
vim.keymap.set("n", "<leader>q", "<cmd>quit<cr>", { desc = "Fenster schließen" })

-- Plugins
require("lazy").setup({
  -- ═══ vim-be-good ═══
  {
    "ThePrimeagen/vim-be-good",
    cmd = "VimBeGood",
  },
})
