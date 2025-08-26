;; -*- no-byte-compile: t; -*-
;;; packages.el

;; To install a package with Doom you must declare them here and run 'doom sync'
;; on the command line, then restart Emacs for the changes to take effect -- or
;; use 'M-x doom/reload'.

;; Vimmacs Additional Packages for Enhanced Performance and Features

;; Performance optimization packages
(package! gcmh)                    ; Garbage Collection Magic Hack for better performance
(package! benchmark-init)         ; Benchmark package loading times

;; Enhanced LSP experience
(package! lsp-treemacs)           ; LSP integration with treemacs
(package! dap-mode)               ; Debug Adapter Protocol support
(package! lsp-origami)            ; Code folding with LSP
(package! consult-lsp)            ; Consult integration for LSP

;; Better completion and snippets
(package! yasnippet-snippets)     ; Collection of yasnippet snippets
(package! consult-yasnippet)      ; Consult interface for yasnippets

;; Language-specific enhancements
(package! rustic)                 ; Enhanced Rust support
(package! cargo)                  ; Rust Cargo integration
(package! flycheck-rust)          ; Rust error checking

(package! python-black)           ; Python code formatter
(package! poetry)                 ; Python Poetry support  
(package! pyvenv)                 ; Python virtual environment support

(package! prettier-js)            ; JavaScript/TypeScript formatter
(package! add-node-modules-path)  ; Add node_modules to PATH
(package! npm-mode)               ; NPM integration

(package! gradle-mode)            ; Gradle build tool support
(package! groovy-mode)            ; Groovy language support

(package! kotlin-mode)            ; Kotlin language support

(package! elixir-mode)            ; Elixir language support
(package! alchemist)              ; Elixir development environment

;; Git and version control enhancements
(package! magit-delta)            ; Better git diff visualization
(package! forge)                  ; GitHub/GitLab integration
(package! git-link)               ; Generate git links
(package! git-timemachine)        ; Browse git history
(package! gitignore-templates)    ; Gitignore templates

;; Project management
(package! projectile-ripgrep)     ; Ripgrep integration for projectile

;; UI enhancements
(package! all-the-icons-dired)    ; Icons in dired
(package! rainbow-delimiters)     ; Rainbow parentheses
(package! highlight-indent-guides); Highlight indentation guides
(package! which-key-posframe)     ; Posframe backend for which-key

;; Productivity tools
(package! restclient)             ; REST client
(package! company-restclient)     ; Company completion for restclient
(package! ob-restclient)          ; Org-babel support for restclient

(package! dockerfile-mode)        ; Docker support
(package! docker-compose-mode)    ; Docker Compose support

(package! yaml-mode)              ; YAML support
(package! json-mode)              ; JSON support

;; Terminal enhancements
(package! vterm-toggle)           ; Better terminal toggling
(package! multi-vterm)            ; Multiple vterm buffers

;; Writing and documentation
(package! markdown-toc)           ; Generate table of contents for Markdown
(package! grip-mode)              ; GitHub-flavored Markdown preview

;; Code analysis and refactoring
(package! symbol-overlay)         ; Highlight symbols
(package! iedit)                  ; Edit multiple regions simultaneously
(package! expand-region)          ; Expand selection incrementally

;; Performance monitoring
(package! esup)                   ; Emacs Start Up Profiler

;; Database support  
(package! sql-indent)             ; Better SQL indentation

;; Additional themes for variety
(package! doom-themes)            ; Additional doom themes
(package! solaire-mode)           ; Visually distinguish buffers

;; Org enhancements
(package! org-superstar)          ; Pretty org bullets
(package! org-fancy-priorities)   ; Fancy priority indicators
(package! org-appear)             ; Make emphasis markers appear when cursor is on them

;; Minibuffer enhancements
(package! embark)                 ; Contextual actions
(package! embark-consult)         ; Embark integration with consult
(package! marginalia)             ; Rich annotations in minibuffer
(package! orderless)              ; Completion style

;; Window management
(package! ace-window)             ; Quick window switching
(package! winner)                 ; Window configuration undo/redo

;; File management
(package! dired-ranger)           ; Dired enhancements
(package! dired-narrow)           ; Filter dired buffer
(package! peep-dired)             ; Preview files in dired

;; String manipulation
(package! string-inflection)      ; Convert string cases

;; HTTP and API tools
(package! httprepl)               ; HTTP REPL

;; Additional language modes that might not be included by default
(package! graphql-mode)           ; GraphQL support
(package! protobuf-mode)          ; Protocol Buffers support
(package! toml-mode)              ; TOML support
(package! nix-mode)               ; Nix support

;; Development workflow
(package! editorconfig)           ; EditorConfig support
(package! envrc)                  ; Direnv integration

;; AI and code assistance (if available)
;; (package! copilot
;;   :recipe (:host github :repo "zerolfx/copilot.el" :files ("*.el" "dist")))

;; Custom packages for Vimmacs integration
;; These would be developed later for deep integration with the Rust backend
;; (package! vimmacs-mode :disable t)  ; Custom mode for Vimmacs integration
;; (package! vimmacs-lsp-bridge :disable t)  ; LSP bridge to Rust backend