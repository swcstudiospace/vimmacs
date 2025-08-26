;;; config.el -*- lexical-binding: t; -*-

;; Place your private configuration here! Remember, you do not need to run 'doom
;; sync' after modifying this file!

;; Vimmacs Doom Emacs Configuration
;; High-performance, modern configuration with LSP integration

;; Load unified keybindings
(load! "keybindings")

;; Load synchronized theme and UI settings
(load! "theme-sync")

;;; Performance Optimizations

;; Increase garbage collection threshold for better performance during startup
(setq gc-cons-threshold (* 50 1000 1000))

;; Increase read process output max for LSP performance  
(setq read-process-output-max (* 1024 1024)) ; 1MB

;; Reduce the frequency of garbage collection by making it happen on
;; focus-out. When there are no active frames, garbage collection is
;; unlikely to be triggered.
(add-hook 'focus-out-hook #'garbage-collect)

;; Unset file-name-handler-alist temporarily to speed up startup
(defvar doom--file-name-handler-alist file-name-handler-alist)
(setq file-name-handler-alist nil)
(add-hook 'emacs-startup-hook
          (lambda ()
            (setq file-name-handler-alist doom--file-name-handler-alist)))

;;; Advanced Performance Optimizations

;; Increase process output buffer size for better LSP performance
(setq process-adaptive-read-buffering nil)

;; Optimize frame rendering
(setq frame-inhibit-implied-resize t
      frame-resize-pixelwise t)

;; Improve scrolling performance
(setq scroll-step 1
      scroll-margin 0
      scroll-conservatively 100000
      scroll-preserve-screen-position 'always
      fast-but-imprecise-scrolling t
      jit-lock-defer-time 0)

;; Optimize font rendering
(setq inhibit-compacting-font-caches t)

;; Reduce startup time by delaying expensive operations
(setq initial-major-mode 'fundamental-mode
      initial-scratch-message nil)

;; Optimize file handling
(setq vc-handled-backends '(Git)
      vc-follow-symlinks t
      find-file-visit-truename t)

;; Improve regex performance
(setq search-whitespace-regexp ".*?"
      isearch-lax-whitespace t
      isearch-regexp-lax-whitespace nil)

;; Memory optimizations
(setq inhibit-startup-screen t
      inhibit-startup-echo-area-message user-login-name
      inhibit-default-init t
      initial-buffer-choice nil)

;; Disable bidirectional text support for performance (if not needed)
(setq bidi-paragraph-direction 'left-to-right
      bidi-inhibit-bpa t)

;; Optimize auto-save and backup
(setq auto-save-default nil
      make-backup-files nil
      create-lockfiles nil)

;;; User Information

(setq user-full-name "Vimmacs User"
      user-mail-address "user@vimmacs.dev")

;;; UI and Theme Configuration

;; Doom exposes five (optional) variables for controlling fonts in Doom:
;;
;; - `doom-font' -- the primary font to use
;; - `doom-variable-pitch-font' -- a non-monospace font (where applicable)
;; - `doom-big-font' -- used for `doom-big-font-mode'; use this for
;;   presentations or streaming.
;; - `doom-unicode-font' -- for unicode glyphs
;; - `doom-serif-font' -- for the `variable-pitch' face

(setq doom-font (font-spec :family "JetBrains Mono" :size 14 :weight 'semi-light)
      doom-variable-pitch-font (font-spec :family "Inter" :size 15)
      doom-big-font (font-spec :family "JetBrains Mono" :size 24))

;; Theme configuration
(setq doom-theme 'doom-one-light)

;; Line numbers configuration  
(setq display-line-numbers-type 'relative)

;; Enable word-wrap for better text editing
(global-visual-line-mode 1)

;;; Window and Layout Configuration

;; Set up better window splitting behavior
(setq split-height-threshold 120
      split-width-threshold 160)

;; Enable winner-mode for window configuration undo/redo
(winner-mode 1)

;; Configure projectile for better project management
(after! projectile
  (setq projectile-project-search-path '("~/src/" "~/projects/")
        projectile-enable-caching t
        projectile-require-project-root nil))

;;; LSP Configuration

(after! lsp-mode
  ;; Performance optimizations
  (setq lsp-idle-delay 0.1
        lsp-file-watch-threshold 5000
        lsp-completion-provider :none  ; Use company-capf instead
        lsp-headerline-breadcrumb-enable t
        lsp-enable-file-watchers nil
        lsp-enable-folding nil
        lsp-enable-symbol-highlighting nil
        lsp-enable-text-document-color nil
        lsp-enable-semantic-highlighting nil
        lsp-enable-indentation nil
        lsp-enable-on-type-formatting nil
        lsp-signature-auto-activate nil
        lsp-modeline-code-actions-enable nil
        lsp-modeline-diagnostics-enable nil
        lsp-log-io nil
        lsp-keep-workspace-alive nil)

  ;; Language-specific configurations
  
  ;; Rust
  (setq lsp-rust-analyzer-cargo-watch-command "check"
        lsp-rust-analyzer-server-display-inlay-hints t
        lsp-rust-analyzer-display-lifetime-elision-hints-enable "skip_trivial"
        lsp-rust-analyzer-display-chaining-hints t
        lsp-rust-analyzer-display-lifetime-elision-hints-use-parameter-names nil
        lsp-rust-analyzer-display-closure-return-type-hints t
        lsp-rust-analyzer-display-parameter-hints nil
        lsp-rust-analyzer-display-reborrow-hints nil)

  ;; Python
  (setq lsp-pyright-multi-root nil
        lsp-pyright-use-library-code-for-types t)

  ;; TypeScript
  (setq lsp-typescript-preferences-import-module-specifier "relative"
        lsp-typescript-suggest-auto-imports t)

  ;; Java
  (setq lsp-java-vmargs '("-XX:+UseParallelGC" "-XX:GCTimeRatio=4" "-XX:AdaptiveSizePolicyWeight=90" "-Dsun.zip.disableMemoryMapping=true" "-Xmx4G" "-Xms1G"))
)

;; Company (completion) configuration
(after! company
  (setq company-idle-delay 0.1
        company-minimum-prefix-length 2
        company-show-quick-access t
        company-selection-wrap-around t
        company-tooltip-align-annotations t
        company-frontends '(company-pseudo-tooltip-frontend
                           company-echo-metadata-frontend))
  
  ;; Better company backends
  (set-company-backend!
    '(text-mode markdown-mode gfm-mode)
    '(:separate company-ispell company-files company-yasnippet))
  
  (set-company-backend!
    '(org-mode)
    '(:separate company-org-roam company-yasnippet company-dabbrev)))

;;; Git and Version Control

(after! magit
  (setq magit-diff-refine-hunk t
        magit-repository-directories '(("~/src" . 2) ("~/projects" . 2))
        magit-save-repository-buffers 'dontask))

;; Configure git-gutter for better diff visualization
(after! git-gutter
  (setq git-gutter:modified-sign "~"
        git-gutter:added-sign "+"
        git-gutter:deleted-sign "-"))

;;; Org Mode Configuration

(after! org
  (setq org-directory "~/org/"
        org-default-notes-file (expand-file-name "notes.org" org-directory)
        org-ellipsis " ▾"
        org-superstar-headline-bullets-list '("◉" "○" "✸" "✿" "✤" "✜" "◆" "▶")
        org-superstar-item-bullet-alist '((?+ . ?➤) (?- . ?✦)) 
        org-log-done 'time
        org-hide-emphasis-markers t
        org-src-preserve-indentation nil
        org-src-tab-acts-natively t
        org-edit-src-content-indentation 2)

  ;; Org agenda configuration
  (setq org-agenda-start-with-log-mode t
        org-agenda-files (list org-directory)
        org-todo-keywords '((sequence "TODO(t)" "PROJ(p)" "LOOP(r)" "STRT(s)" "WAIT(w)" "HOLD(h)" "IDEA(i)" "|" "DONE(d)" "KILL(k)")
                           (sequence "[ ](T)" "[-](S)" "[?](W)" "|" "[X](D)"))
        org-todo-keyword-faces '(("TODO" :foreground "#7c7c75" :weight normal :underline t)
                                ("PROJ" :foreground "#009688" :weight normal :underline t)
                                ("LOOP" :foreground "#0098dd" :weight normal :underline t)
                                ("STRT" :foreground "#4fc3f7" :weight normal :underline t)
                                ("WAIT" :foreground "#9f7efe" :weight normal :underline t)
                                ("HOLD" :foreground "#f57c00" :weight normal :underline t)
                                ("IDEA" :foreground "#daa520" :weight normal :underline t)
                                ("DONE" :foreground "#50a14f" :weight normal :underline t)
                                ("KILL" :foreground "#ff6480" :weight normal :underline t))))

;;; Keybinding Configuration

;; Custom keybindings for unified experience with NeoVim
(map! :leader
      :desc "Find file in project" "f f" #'+default/find-file-under-here
      :desc "Find recently opened files" "f r" #'recentf-open-files
      :desc "Search in project" "s p" #'+default/search-project
      :desc "Search current directory" "s d" #'+default/search-cwd
      :desc "Switch workspace buffer" "b b" #'persp-switch-to-buffer
      :desc "Previous buffer" "b p" #'previous-buffer
      :desc "Next buffer" "b n" #'next-buffer
      :desc "Kill buffer" "b d" #'kill-current-buffer
      :desc "Toggle neotree" "e" #'+neotree/toggle
      :desc "Open terminal" "o t" #'+vterm/here
      :desc "Toggle terminal popup" "t t" #'+vterm/toggle)

;; Evil mode enhancements
(after! evil
  (setq evil-split-window-below t
        evil-vsplit-window-right t
        evil-kill-on-visual-paste nil))

;; Which-key configuration
(after! which-key
  (setq which-key-idle-delay 0.5
        which-key-idle-secondary-delay 0.05)
  (which-key-setup-side-window-bottom))

;;; Language-Specific Configurations

;; Rust configuration
(after! rust-mode
  (setq rust-format-on-save t)
  (add-hook 'rust-mode-hook
            (lambda ()
              (setq indent-tabs-mode nil)
              (setq rust-format-on-save t))))

;; Python configuration  
(after! python-mode
  (setq python-shell-interpreter "python3"
        python-indent-offset 4))

;; JavaScript/TypeScript configuration
(after! js2-mode
  (setq js2-basic-offset 2
        js-indent-level 2))

(after! typescript-mode
  (setq typescript-indent-level 2))

;; Java configuration
(after! java-mode
  (setq c-basic-offset 4))

;; Kotlin configuration  
(after! kotlin-mode
  (setq kotlin-tab-width 4))

;; Elixir configuration
(after! elixir-mode
  (add-hook 'elixir-mode-hook
            (lambda () (add-hook 'before-save-hook 'elixir-format nil t))))

;; C/C++ configuration
(after! cc-mode
  (setq c-basic-offset 4
        c-default-style '((java-mode . "java")
                         (awk-mode . "awk")
                         (other . "stroustrup"))))

;;; Terminal and Shell Configuration

(after! vterm
  (setq vterm-max-scrollback 10000
        vterm-buffer-name-string "vterm %s"))

;;; Dired Configuration

(after! dired
  (setq dired-listing-switches "-agho --group-directories-first"
        dired-omit-files "^\\.[^.].*"
        dired-omit-verbose nil
        dired-hide-details-hide-symlink-targets nil
        delete-by-moving-to-trash t))

;;; Auto-save and Backup Configuration

(setq auto-save-default t
      make-backup-files nil
      auto-save-list-file-prefix (expand-file-name "auto-save-" doom-cache-dir))

;;; Performance Monitoring

;; Add startup time reporting
(add-hook 'emacs-startup-hook
          (lambda ()
            (message "Emacs loaded in %s with %d garbage collections."
                     (format "%.2f seconds"
                             (float-time
                              (time-subtract after-init-time before-init-time)))
                     gcs-done)))

;;; Custom Functions

(defun vimmacs/reload-config ()
  "Reload the Doom config."
  (interactive)
  (doom/reload))

(defun vimmacs/open-config ()
  "Open the Doom config directory."
  (interactive)
  (doom/open-private-config))

(defun vimmacs/toggle-transparency ()
  "Toggle frame transparency."
  (interactive)
  (let ((alpha (frame-parameter nil 'alpha)))
    (set-frame-parameter
     nil 'alpha
     (if (eql (cond ((numberp alpha) alpha)
                    ((numberp (cdr alpha)) (cdr alpha))
                    ;; Also handle undocumented (<active> <inactive>) form.
                    ((numberp (cadr alpha)) (cadr alpha)))
              100)
         '(85 . 50) '(100 . 100)))))

;; Custom keybindings for Vimmacs functions
(map! :leader
      :desc "Reload config" "h r" #'vimmacs/reload-config
      :desc "Open config" "h o" #'vimmacs/open-config
      :desc "Toggle transparency" "w t" #'vimmacs/toggle-transparency)

;;; LSP Diagnostics and Error Display

(after! flycheck
  (setq flycheck-indication-mode 'right-fringe
        flycheck-check-syntax-automatically '(save mode-enabled)))

;;; Tree-sitter Configuration

(after! tree-sitter
  (setq tree-sitter-debug-mode nil
        tree-sitter-debug-jump-buttons t
        tree-sitter-debug-highlight-jump-region t))

;;; Modeline Customization

(after! doom-modeline
  (setq doom-modeline-buffer-file-name-style 'truncate-upto-project
        doom-modeline-icon t
        doom-modeline-major-mode-icon t
        doom-modeline-major-mode-color-icon t
        doom-modeline-buffer-state-icon t
        doom-modeline-buffer-modification-icon t
        doom-modeline-unicode-fallback nil
        doom-modeline-minor-modes nil
        doom-modeline-enable-word-count nil
        doom-modeline-continuous-word-count-modes '(markdown-mode gfm-mode org-mode)
        doom-modeline-buffer-encoding t
        doom-modeline-indent-info nil
        doom-modeline-checker-simple-format t
        doom-modeline-number-limit 99
        doom-modeline-vcs-max-length 12
        doom-modeline-persp-name t
        doom-modeline-lsp t
        doom-modeline-github nil
        doom-modeline-github-interval (* 30 60)
        doom-modeline-env-version t
        doom-modeline-env-enable-python t
        doom-modeline-env-enable-ruby t
        doom-modeline-env-enable-perl t
        doom-modeline-env-enable-go t
        doom-modeline-env-enable-elixir t
        doom-modeline-env-enable-rust t))

;;; Format on Save Configuration

;; Enable format-on-save for specific modes
(add-hook 'rust-mode-hook (lambda () (add-hook 'before-save-hook 'rust-format-buffer nil 'local)))
(add-hook 'python-mode-hook (lambda () (add-hook 'before-save-hook 'py-isort-before-save nil 'local)))
(add-hook 'js2-mode-hook (lambda () (add-hook 'before-save-hook 'prettier-js nil 'local)))
(add-hook 'typescript-mode-hook (lambda () (add-hook 'before-save-hook 'prettier-js nil 'local)))

;;; Workspace Configuration

(after! persp-mode
  (setq persp-auto-resume-time -1.0
        persp-auto-save-opt 1))

;;; Final Performance Tweaks

;; Reduce rendering workload by not rendering cursors or regions in non-focused windows
(setq-default cursor-in-non-selected-windows nil)
(setq highlight-nonselected-windows nil)

;; Disable warnings from legacy advice API
(setq ad-redefinition-action 'accept)

;; Remove command line options that aren't relevant to our current OS
(unless IS-MAC (setq command-line-ns-option-alist nil))
(unless IS-LINUX (setq command-line-x-option-alist nil))

;; Resizing the Emacs frame can be a terribly expensive part of changing the
;; font. By inhibiting this, we easily halve startup times with fonts that are
;; larger than the system default.
(setq frame-inhibit-implied-resize t)

;; The GC introduces annoying pauses and stuttering into our Emacs experience,
;; so we use `gcmh' to stave off the GC while we're using Emacs, and provoke it
;; when it's idle.
(use-package! gcmh
  :demand t
  :config
  (gcmh-mode 1))

(message "🚀 Vimmacs Doom Emacs configuration loaded successfully!")