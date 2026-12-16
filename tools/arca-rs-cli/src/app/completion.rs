//! Static, offline shell completions. Tab never invokes arca or reads a profile.
use super::{COMMANDS, Result, Value, home, invoice, json};
use std::path::Path;

const SHELLS: &str = "bash zsh fish";
const SERVICES: &str = "wsfev1 wsfexv1 wsfecred wscdc ws_sr_constancia_inscripcion";
const KINDS: &str = "1 2 3 4 6 7 8 9 11 12 13 15";
const SERIES: &str = "1 2 3 4 6 7 8 9 11 12 13 15 19 20 21 201 202 203 206 207 208 211 212 213";
const ENVIRONMENTS: &str = "homologation production";
const PAPER: &str = "a4 58 80";
const UNSUPPORTED: &str = "Elegí bash, zsh o fish.";

// First match wins. The key is count:command:subcommand:previous, with
// leading global options and the current (partial) word already removed.
// File positions use the shell's native quoting. Leave IDs, free text,
// attestations, approval codes and submission flags to the operator.
const FILES: &str = "@files";
/// Reuse the public command vocabulary for nested help. Free text, paths
/// and option values must not be interpreted as command names.
pub(super) fn help_topic<'a>(args: &[&'a str]) -> Option<&'a str> {
    match args {
        ["invoice", "sample"] => Some("invoice sample"),
        ["invoice", "types" | "example"] => Some("invoice types"),
        ["invoice", "batch"] => Some("invoice batch"),
        ["invoice", "pdf"] => Some("invoice pdf"),
        ["invoice", "create"] => Some("invoice create"),
        [
            "invoice",
            "get" | "last" | "list" | "lookup" | "recent" | "reconcile",
        ] => Some("invoice queries"),
        ["profiles", "print", "example" | "set" | "clear" | "show"] => Some("profiles"),
        [command, verb] if *command != "help" && !verb.starts_with('-') => {
            let pattern = format!("1:{command}:*");
            RULES
                .iter()
                .any(|&(key, words)| {
                    key == pattern
                        && words != FILES
                        && words.split_ascii_whitespace().any(|v| v == *verb)
                })
                .then_some(*command)
        }
        _ => None,
    }
}

const RULES: &[(&str, &str)] = &[
    (
        "1:invoice:*",
        "sample types example new create apply-customer batch list get last recent lookup reconcile pdf",
    ),
    ("1:profiles:*", "list use print"),
    ("2:profiles:print:*", "show set example clear"),
    ("3:profiles:print:set", FILES),
    (
        "1:tables:*",
        "vouchers documents vat recipient-vat currencies taxes concepts options countries points activities",
    ),
    ("1:fce:*", "threshold"),
    ("1:vat-book:*", "sales"),
    ("3:vat-book:sales:*", "--output"),
    ("*:vat-book:sales:--output", FILES),
    ("1:data:*", "status backups"),
    ("1:monotributo:*", "categories current simulate"),
    ("1:verify:*", "--manual"),
    (
        "1:contacts:*",
        "list get add update add-export update-export remove search history from-invoice",
    ),
    ("1:templates:*", "list get add update remove"),
    ("1:taxpayer:*", "lookup"),
    ("1:desktop:*", "create"),
    ("1:points:*", "list"),
    (
        "1:health:*",
        "--all wsfev1 wsfexv1 wsfecred wscdc ws_sr_constancia_inscripcion",
    ),
    ("1:activities:*", "list"),
    ("1:sandbox:*", "start"),
    ("1:mcp:*", "serve"),
    ("1:qr:*", "check encode decode wscdc"),
    ("1:export:*", "json csv"),
    ("1:completions:*", "bash zsh fish install"),
    ("1:help:*", COMMANDS),
    ("1:preview:*", PAPER),
    ("1:doctor:*", "pem encrypted pfx --trust"),
    ("1:preflight:*", ENVIRONMENTS),
    ("1:rotation:*", ENVIRONMENTS),
    ("1:relationship:*", "certificates portal delegate"),
    (
        "2:relationship:certificates:*",
        "missing pending accepted visible",
    ),
    ("2:relationship:portal:*", "pending accepted visible"),
    ("2:relationship:delegate:*", "new pending accepted linked"),
    ("2:doctor:--trust:*", ENVIRONMENTS),
    ("4:doctor:--trust:*", "pem encrypted pfx"),
    ("2:completions:install:*", SHELLS),
    ("3:completions:install:*", FILES),
    ("2:monotributo:categories:*", "A B C D E F G H I J K --full"),
    ("2:monotributo:simulate:*", "services goods -"),
    ("3:monotributo:simulate:*", ""),
    ("2:taxpayer:lookup:*", "self"),
    (
        "2:invoice:example:*",
        "A B C E FCE B-foreign E-goods E-other batch 1 2 3 4 6 7 8 9 11 12 13 15 19 20 21 201 202 203 206 207 208 211 212 213",
    ),
    ("2:invoice:last:*", SERIES),
    ("2:invoice:recent:*", SERIES),
    ("*:invoice:recent:*", "--offline --refresh"),
    ("3:invoice:lookup:*", "--offline --refresh"),
    ("2:invoice:pdf:*", ""),
    ("2:invoice:create:*", FILES),
    ("3:invoice:apply-customer:*", FILES),
    ("4:invoice:apply-customer:*", "--save-draft"),
    ("2:invoice:batch:*", FILES),
    ("2:verify:--manual:*", FILES),
    ("1:restore:*", FILES),
    ("1:backup:*", FILES),
    ("1:keygen:*", FILES),
    ("2:export:*", FILES),
    ("*:csr:*", FILES),
    ("*:doctor:*", FILES),
    ("*:rotation:*", FILES),
    ("*:init:*:--env", "production homologation sandbox"),
    ("*:init:*:--class", "A B C"),
    ("*:login:*:--service", SERVICES),
    ("*:invoice:new:--kind", KINDS),
    ("*:invoice:new:--document-type", "80 86 87 96 99"),
    ("*:contacts:add:--document-type", "80 86 87 96 99"),
    ("*:contacts:update:--document-type", "80 86 87 96 99"),
    ("*:invoice:new:--vat-status", "1 4 5 6 7 8 9 10 13 15 16"),
    (
        "*:invoice:new:--vat",
        "0 2.5 5 10.5 21 27 exempt non_taxable class_c",
    ),
    ("*:invoice:pdf:--paper", PAPER),
    ("*:invoice:pdf:--output", FILES),
    ("*:invoice:sample:--output", FILES),
    ("*:invoice:*:--pdf", FILES),
    ("*:invoice:*:--save-draft", FILES),
    ("*:invoice:*:--preview-pdf", FILES),
    ("*:invoice:*:--paper", PAPER),
    ("*:login:*:--cert", FILES),
    ("*:login:*:--key", FILES),
    ("*:login:*:--ticket-key", FILES),
    ("*:init:*:--issuer-file", FILES),
    ("*:qr:*:--input", FILES),
    ("*:qr:*:--csv", "--input"),
    ("*:qr:wscdc:--original-currency", "--csv --input"),
    ("2:qr:wscdc:*", "--original-currency --csv --input"),
    ("2:qr:*", "--csv --input"),
    (
        "*:login:*:--encrypted",
        "--cert --key --service --ticket-key",
    ),
    ("*:logs:*:--follow", "--limit"),
    ("*:sandbox:start:--once", "--port"),
    ("*:*:*:--*", ""),
    (
        "1:init:*",
        "--demo --profile --env --point --class --issuer-file --issuer",
    ),
    (
        "*:init:*",
        "--profile --env --point --class --issuer-file --issuer",
    ),
    ("*:promote:*", "--profile --point"),
    (
        "*:login:*",
        "--cert --key --encrypted --service --ticket-key",
    ),
    ("*:logs:*", "--follow --limit"),
    ("*:sandbox:start:*", "--port --once"),
    ("*:invoice:pdf:*", "--output --paper"),
    ("*:invoice:sample:*", "--output --paper"),
    ("*:invoice:create:*", "--save-draft --preview-pdf --paper"),
    ("*:contacts:add-export:*", "--name --address"),
    ("*:contacts:update-export:*", "--name --address"),
    (
        "*:contacts:add:*",
        "--document-type --name --address --email --payment-terms --note",
    ),
    (
        "*:contacts:update:*",
        "--document-type --name --address --email --payment-terms --note --clear-name --clear-address --clear-email --clear-payment-terms --clear-note",
    ),
    (
        "*:invoice:new:*",
        "--kind --amount --description --quantity --customer --template --vat --date --number --issuer-name --original --original-date --service-start --service-end --due --document-type --document --vat-status --name --payment-terms --customer-address --note --save-draft --preview-pdf --paper",
    ),
    (
        "*:monotributo:simulate:*",
        "--rent --area --energy --unit-price",
    ),
];

// Bash 3.2 and zsh share this function body. Both receive only the words
// before the cursor. All substitutions in the template are static CLI metadata.
const BODY: &str = r#"
  local prev='' item arg kind='' extra='--json --profile' choices=''
  if [[ "${1-}" == --json ]]; then shift; extra='--profile'; fi
  if [[ "${1-}" == --profile ]]; then
    (( $# >= 2 )) || return 0
    shift 2
    extra=''
  fi
  case "${1-}" in
@aliases
  esac
  for arg in "$@"; do
    if [[ "$prev" == --kind ]]; then kind=$arg; fi
    prev=$arg
  done
  case "$#:${1-}:${2-}:$prev" in
    0:*) choices="@commands --help --version $extra" ;;
@rules
  esac
  local -a matches
  matches=()
  for item in @split; do
    if [[ "$item" == --* ]]; then
      for arg in "$@"; do
        [[ "$arg" == "$item" ]] && continue 2
        case "$arg:$item" in
          --issuer:--issuer-file|--issuer-file:--issuer|--customer:--name|--customer:--document*|--customer:--vat-status|--name:--customer|--document*:--customer|--vat-status:--customer) continue 2 ;;
        esac
      done
      case "$kind:$item" in
        1:--original*|4:--original*|6:--original*|9:--original*|11:--original*|15:--original*) continue ;;
      esac
      [[ "$item" == --unit-price && "${3-}" != goods ]] && continue
    fi
    matches+=("$item")
  done
"#;

const BASH: &str = r#"_arca_complete() {
  COMPREPLY=()
  local current=${COMP_WORDS[COMP_CWORD]-}
  set -- "${COMP_WORDS[@]:1:COMP_CWORD-1}"
@body
  for item in ${matches[@]+"${matches[@]}"}; do
    [[ "$item" == "$current"* ]] && COMPREPLY+=("$item")
  done
  return 0
}
complete -o filenames -F _arca_complete arca"#;

const ZSH: &str = r#"#compdef arca
  emulate -L zsh
  set -- "${(@)words[2,CURRENT-1]}"
@body
  (( $#matches )) && compadd -- "${matches[@]}""#;

const FISH: &str = r#"function __arca_complete
    set -l args (commandline -opc)
    set -e args[1]
    set -l extra --json --profile
    if test "$args[1]" = --json
        set -e args[1]
        set extra --profile
    end
    if test "$args[1]" = --profile
        test (count $args) -ge 2; or return
        set -e args[1..2]
        set extra
    end
    switch "$args[1]"
@aliases
    end
    set -l kind
    set -l i (contains -i -- --kind $args)
    if test -n "$i"
        set kind $args[(math $i + 1)]
    end
    set -l choices
    switch (count $args)":$args[1]:$args[2]:$args[-1]"
        case '0:*'
            set choices @commands --help --version $extra
@rules
    end
    for item in $choices
        if string match -q -- '--*' "$item"
            contains -- "$item" $args; and continue
            switch "$item"
                case --issuer
                    contains -- --issuer-file $args; and continue
                case --issuer-file
                    contains -- --issuer $args; and continue
                case --name '--document*' --vat-status
                    contains -- --customer $args; and continue
                case --customer
                    contains -- --name $args; and continue
                    contains -- --document $args; and continue
                    contains -- --document-type $args; and continue
                    contains -- --vat-status $args; and continue
                case '--original*'
                    contains -- "$kind" 1 4 6 9 11 15; and continue
                case --unit-price
                    test "$args[3]" = goods; or continue
            end
        end
        printf '%s\n' "$item"
    end
end
complete -c arca -f -a '(__arca_complete)'"#;

pub(super) fn script(shell: &str) -> Result<String> {
    let (template, file_action) = match shell {
        "bash" => (
            BASH.replace("@body", BODY).replace("@split", "$choices"),
            r#"while IFS= read -r item; do COMPREPLY+=("$item"); done < <(compgen -f -- "$current"); return 0"#,
        ),
        "zsh" => (
            ZSH.replace("@body", BODY).replace("@split", "${=choices}"),
            "_files; return",
        ),
        "fish" => (
            FISH.to_owned(),
            "__fish_complete_path (commandline -ct); return",
        ),
        _ => return Err(UNSUPPORTED.into()),
    };
    let aliases = COMMANDS
        .split_ascii_whitespace()
        .filter_map(|name| invoice::shortcut(name).map(|kind| (name, kind)))
        .map(|(name, kind)| {
            if shell == "fish" {
                format!("        case {name}\n            set args invoice new --kind {kind} $args[2..]\n")
            } else {
                format!("    {name}) shift; set -- invoice new --kind {kind} \"$@\" ;;\n")
            }
        })
        .collect::<String>();
    let rules = RULES
        .iter()
        .map(|&(pattern, choices)| {
            let action = match (choices, shell) {
                (FILES, _) => file_action.to_owned(),
                ("", "fish") => "set choices".to_owned(),
                (_, "fish") => format!("set choices {choices}"),
                _ => format!("choices='{choices}'"),
            };
            if shell == "fish" {
                format!("        case '{pattern}'\n            {action}\n")
            } else {
                format!("    {pattern}) {action} ;;\n")
            }
        })
        .collect::<String>();
    Ok(template
        .replace("@commands", COMMANDS)
        .replace("@aliases", aliases.trim_end())
        .replace("@rules", rules.trim_end()))
}

pub(super) fn install(shell: &str, dir: &str) -> Result<Value> {
    let (file, activate) = match shell {
        "bash" => ("arca.bash", "source ./arca.bash"),
        "zsh" => (
            "_arca",
            r#"autoload -Uz compinit && compinit -D && autoload -Uz "$PWD/_arca" && compdef _arca arca"#,
        ),
        "fish" => ("arca.fish", "source ./arca.fish"),
        _ => return Err(UNSUPPORTED.into()),
    };
    let dir = Path::new(dir);
    if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
        return Err("Elegí un directorio existente de confianza, sin enlaces simbólicos.".into());
    }
    let mut data = script(shell)?;
    data.push('\n');
    home::save(&dir.join(file), data.as_bytes(), false)?;
    Ok(json!({
        "title":"Autocompletado instalado",
        "shell":shell,
        "file":file,
        "activate":activate,
        "message":"Para activar en esta sesión, ejecutá la línea de activación desde el directorio elegido. No se modificó tu configuración."
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, io, process::Command};

    #[test]
    fn install_matches_stdout_and_preserves_existing_files() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("shell scripts");
        fs::create_dir(&dir).unwrap();
        let name = dir.to_str().unwrap();
        assert!(install("unknown", name).is_err());
        assert!(install("bash", "").is_err());
        assert!(install("bash", dir.join("absent").to_str().unwrap()).is_err());
        for (shell, file) in [
            ("bash", "arca.bash"),
            ("zsh", "_arca"),
            ("fish", "arca.fish"),
        ] {
            let result = install(shell, name).unwrap();
            assert_eq!(result["file"], file);
            assert!(result["activate"].as_str().is_some_and(|s| !s.is_empty()));
            let path = dir.join(file);
            let content = fs::read_to_string(&path).unwrap();
            assert_eq!(content, format!("{}\n", script(shell).unwrap()));
            for flag in ["--submit", "--confirm", "--approve"] {
                assert!(!content.contains(flag));
            }
            fs::write(&path, "existing").unwrap();
            assert!(install(shell, name).is_err());
            assert_eq!(fs::read_to_string(path).unwrap(), "existing");
        }
        assert_eq!(fs::read_dir(dir).unwrap().count(), 3);
    }

    // Exercise the generated code when a shell is available. Use fixed,
    // synthetic words and a private home without sourcing user configuration.
    #[test]
    fn available_shells_complete_options_in_context() {
        let dir = tempfile::tempdir().unwrap();
        for shell in SHELLS.split_ascii_whitespace() {
            install(shell, dir.path().to_str().unwrap()).unwrap();
            for (prefix, expected, absent) in [
                ("--json --profile demo invoice", "recent", "activities"),
                ("init --env", "production", "--class"),
                ("init --issuer-file file", "--point", "--issuer"),
                ("login --service", "wsfexv1", "--cert"),
                ("invoice new --kind", "15", "19"),
                ("invoice pdf id --paper", "58", "--output"),
                ("invoice sample", "--output", "--submit"),
                ("vat-book", "sales", "invoice"),
                ("vat-book sales 2025-11", "--output", "--submit"),
                ("invoice sample --paper", "80", "--output"),
                ("invoice new --vat", "10.5", "--date"),
                ("contacts add demo 12345678 5", "--note", "--clear-note"),
                (
                    "contacts update demo 12345678 5 --document-type",
                    "86",
                    "--name",
                ),
                ("contacts add-export demo 212 x", "--address", "--email"),
                (
                    "invoice apply-customer demo draft.json",
                    "--save-draft",
                    "--submit",
                ),
                ("ncb --amount 20", "--original", "--amount"),
                ("fc --name demo", "--document", "--customer"),
                ("fc", "--quantity", "--kind"),
                ("monotributo simulate services 1", "--rent", "--unit-price"),
                ("completions install", "fish", "install"),
                ("data", "backups", "new"),
            ] {
                let mut cmd = Command::new(shell);
                let words = prefix.split_ascii_whitespace();
                match shell {
                    "bash" => cmd
                        .args([
                            "--norc",
                            "--noprofile",
                            "-uc",
                            r#"
                        source ./arca.bash
                        COMP_WORDS=(arca "$@" "")
                        COMP_CWORD=$((${#COMP_WORDS[@]} - 1))
                        _arca_complete
                        printf '%s\n' "${COMPREPLY[@]}"
                    "#,
                            "probe",
                        ])
                        .args(words),
                    "zsh" => cmd
                        .args([
                            "-fc",
                            r#"
                        compadd() { shift; print -rl -- "$@" }
                        words=(arca "$@" "")
                        CURRENT=$#words
                        source ./_arca
                    "#,
                            "probe",
                        ])
                        .args(words),
                    _ => cmd
                        .args(["-N", "-c", r#"source ./arca.fish; complete -C "$argv[1]""#])
                        .arg(format!("arca {prefix} ")),
                };
                let result = cmd
                    .current_dir(dir.path())
                    .env("HOME", dir.path())
                    .env("XDG_CONFIG_HOME", dir.path())
                    .env("XDG_DATA_HOME", dir.path())
                    .env_remove("BASH_ENV")
                    .output();
                let output = match result {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => break,
                    other => other.unwrap(),
                };
                assert!(
                    output.status.success() && output.stderr.is_empty(),
                    "{shell} {prefix}: {output:?}"
                );
                let text = String::from_utf8(output.stdout).unwrap();
                let choices: Vec<_> = text.split_ascii_whitespace().collect();
                assert!(
                    choices.contains(&expected) && !choices.contains(&absent),
                    "{shell} {prefix}: {text}"
                );
            }
        }
    }
}
