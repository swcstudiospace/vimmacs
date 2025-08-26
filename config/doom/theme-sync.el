;;; theme-sync.el --- Auto-generated synchronized theme configuration -*- lexical-binding: t; -*-

;;; Commentary:
;; This file contains theme configuration synchronized with NeoVim
;; for a unified Vimmacs IDE experience.

;;; Code:

;; Theme: catppuccin-mocha
;; Font size: 14

;; Load the synchronized theme
(load-theme 'catppuccin t)

;; Font configuration - synchronized with NeoVim
(set-face-attribute 'default nil 
                    :family "JetBrains Mono" 
                    :height 140)

;; Set variable-pitch font for better text rendering
(set-face-attribute 'variable-pitch nil
                    :family "Inter"
                    :height 150)

;;; Unified UI Settings

;; Line numbers and cursor - consistent with NeoVim
(global-display-line-numbers-mode 1)
(setq display-line-numbers-type 'relative)
(global-hl-line-mode 1)

;; Split layout preferences - consistent with NeoVim  
(setq split-height-threshold nil)
(setq split-width-threshold 0)

;; Consistent sidebar and folding behavior
(setq-default left-fringe-width 8)
(setq-default right-fringe-width 8)

;; Window and buffer management - unified experience
(setq window-min-width 30)
(setq fit-window-to-buffer-horizontally t)
(setq even-window-sizes nil)

;; Consistent indentation and formatting
(setq-default indent-tabs-mode nil)
(setq-default tab-width 2)
(electric-indent-mode 1)
(show-paren-mode 1)

;; Search and completion UI consistency
(setq search-highlight t)
(setq search-whitespace-regexp ".*?")
(setq isearch-lax-whitespace t)
(setq isearch-regexp-lax-whitespace nil)

;;; LSP and Diagnostic Display

;; LSP UI consistency with NeoVim
(after! lsp-mode
  (setq lsp-ui-doc-enable t
        lsp-ui-doc-use-childframe t
        lsp-ui-doc-position 'bottom
        lsp-ui-doc-include-signature t
        lsp-ui-doc-border "solid"
        lsp-ui-sideline-enable nil
        lsp-ui-sideline-ignore-duplicate t
        lsp-ui-sideline-show-symbol t
        lsp-ui-sideline-show-hover t
        lsp-ui-sideline-show-diagnostics nil
        lsp-ui-sideline-show-code-actions t
        lsp-ui-peek-enable t
        lsp-ui-peek-peek-height 20
        lsp-ui-peek-list-width 50
        lsp-ui-peek-fontify 'on-demand))

;; Flycheck diagnostics - consistent with LSP diagnostics
(after! flycheck
  (setq flycheck-indication-mode 'right-fringe
        flycheck-emacs-lisp-load-path 'inherit
        flycheck-check-syntax-automatically '(save idle-change new-line mode-enabled)
        flycheck-idle-change-delay 0.8
        flycheck-display-errors-delay 0.9))

;;; Project and File Management

;; Projectile - consistent with telescope behavior
(after! projectile
  (setq projectile-completion-system 'ivy
        projectile-enable-caching t
        projectile-indexing-method 'alien
        projectile-sort-order 'recentf))

;; Treemacs - consistent file tree with nvim-tree
(after! treemacs
  (setq treemacs-width 30
        treemacs-is-never-other-window t
        treemacs-sorting 'alphabetic-case-insensitive-asc
        treemacs-follow-mode t
        treemacs-filewatch-mode t
        treemacs-fringe-indicator-mode 'always
        treemacs-git-mode 'deferred))

;;; Terminal Integration

;; Vterm - consistent with toggleterm
(after! vterm
  (setq vterm-max-scrollback 5000
        vterm-buffer-name-string "vterm %s"
        vterm-kill-buffer-on-exit t))

;; Multi-vterm for consistency
(after! multi-vterm
  (setq multi-vterm-buffer-name "terminal"
        multi-vterm-program "/bin/zsh"))

;;; Search and Navigation

;; Ivy/Counsel - consistent with telescope
(after! ivy
  (setq ivy-use-virtual-buffers t
        ivy-count-format "(%d/%d) "
        ivy-on-del-error-function nil
        ivy-initial-inputs-alist nil))

;; Counsel configuration
(after! counsel
  (setq counsel-find-file-ignore-regexp "\\(?:^[#.]\\)\\|\\(?:[#~]$\\)\\|\\.\\(?:o\\|so\\|a\\|pdf\\|gz\\|zip\\)$"))

;;; Completion Framework

;; Company - consistent completion behavior
(after! company
  (setq company-idle-delay 0.2
        company-minimum-prefix-length 2
        company-show-numbers t
        company-tooltip-limit 14
        company-tooltip-align-annotations t
        company-require-match 'never
        company-global-modes '(not erc-mode message-mode help-mode gud-mode)))

;;; Git Integration

;; Magit - consistent with git operations
(after! magit
  (setq magit-revision-show-gravatars '("^Author:     " . "^Commit:     ")
        magit-display-buffer-function #'magit-display-buffer-same-window-except-diff-v1))

;;; Org Mode Consistency

;; Org mode - unified appearance
(after! org
  (setq org-hide-emphasis-markers t
        org-pretty-entities t
        org-ellipsis " ▼ "
        org-agenda-block-separator ""
        org-fontify-whole-heading-line t
        org-fontify-done-headline t
        org-fontify-quote-and-verse-blocks t))

;;; Window Management

;; Winner mode for consistent window management
(winner-mode 1)

;; Ace-window for quick window switching
(after! ace-window
  (setq aw-keys '(?a ?s ?d ?f ?g ?h ?j ?k ?l)
        aw-scope 'frame
        aw-background nil))

;;; Modeline Configuration

;; Doom modeline - consistent status information
(after! doom-modeline
  (setq doom-modeline-height 25
        doom-modeline-bar-width 3
        doom-modeline-window-width-limit fill-column
        doom-modeline-project-detection 'projectile
        doom-modeline-buffer-file-name-style 'truncate-with-project
        doom-modeline-icon (display-graphic-p)
        doom-modeline-major-mode-icon t
        doom-modeline-major-mode-color-icon t
        doom-modeline-buffer-state-icon t
        doom-modeline-buffer-modification-icon t
        doom-modeline-unicode-fallback nil
        doom-modeline-minor-modes nil))

;;; Performance Optimizations for UI Consistency

;; Smooth scrolling
(setq scroll-margin 0
      scroll-conservatively 100000
      scroll-preserve-screen-position 'always)

;; Fast window switching
(setq fast-but-imprecise-scrolling t
      jit-lock-defer-time 0)

;; Reduce mode line updates
(setq mode-line-format
      (delq 'mode-line-modes mode-line-format))

(provide 'theme-sync)
;;; theme-sync.el ends here