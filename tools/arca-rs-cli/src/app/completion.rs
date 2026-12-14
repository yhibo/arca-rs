//! Static completion scripts. Generation and completion never inspect user data.
use super::{COMMANDS, Result};
use std::fmt::Write;

const COMMAND_GROUPS: &[(&str, &str)] = &[
    (
        "invoice",
        "example new create batch list get last lookup reconcile pdf",
    ),
    ("profiles", "list use"),
    ("contacts", "list get add update remove"),
    ("templates", "list get add update remove"),
    ("taxpayer", "lookup"),
    ("desktop", "create"),
    ("points", "list"),
    (
        "health",
        "--all wsfev1 wsfexv1 wsfecred wscdc ws_sr_constancia_inscripcion",
    ),
    ("activities", "list"),
    ("sandbox", "start"),
    ("mcp", "serve"),
    ("qr", "check encode decode wscdc"),
    ("export", "json csv"),
    ("completions", "bash zsh fish"),
    ("logs", "--follow --limit"),
    (
        "init",
        "--demo --profile --env --point --class --issuer-file --issuer",
    ),
    ("login", "--cert --key --encrypted --service --ticket-key"),
    ("help", COMMANDS),
];
const EXAMPLES: &str = "A B C E FCE 19 20 21 201 202 203 206 207 208 211 212 213";

pub(super) fn script(shell: &str) -> Result<String> {
    let mut output = String::new();
    let top = format!("{COMMANDS} --json --profile --help --version");
    match shell {
        "bash" => {
            output.push_str("_arca_complete() {\n  local cmd=1 choices= current\n  current=${COMP_WORDS[COMP_CWORD]}\n  [[ ${COMP_WORDS[cmd]} == --json ]] && ((cmd+=1))\n  [[ ${COMP_WORDS[cmd]} == --profile ]] && ((cmd+=2))\n");
            writeln!(output, "  if ((COMP_CWORD == cmd)); then choices='{top}'").unwrap();
            output
                .push_str("  elif ((COMP_CWORD == cmd+1)); then\n    case ${COMP_WORDS[cmd]} in\n");
            for (name, choices) in COMMAND_GROUPS {
                writeln!(output, "      {name}) choices='{choices}' ;;").unwrap();
            }
            output.push_str("    esac\n  elif ((COMP_CWORD == cmd+2)) && [[ ${COMP_WORDS[cmd]} == invoice && ${COMP_WORDS[cmd+1]} == example ]]; then\n");
            writeln!(output, "    choices='{EXAMPLES}'").unwrap();
            output.push_str("  fi\n  COMPREPLY=()\n  local item\n  for item in $choices; do\n    [[ $item == \"$current\"* ]] && COMPREPLY+=(\"$item\")\n  done\n  return 0\n}\ncomplete -o default -F _arca_complete arca");
        }
        "zsh" => {
            output.push_str("#compdef arca\nlocal cmd=2\n[[ $words[$cmd] == --json ]] && ((cmd+=1))\n[[ $words[$cmd] == --profile ]] && ((cmd+=2))\n");
            writeln!(output, "if ((CURRENT == cmd)); then compadd -- {top}").unwrap();
            output.push_str("elif ((CURRENT == cmd+1)); then\n  case $words[$cmd] in\n");
            for (name, choices) in COMMAND_GROUPS {
                writeln!(output, "    {name}) compadd -- {choices} ;;").unwrap();
            }
            output.push_str("    *) _files ;;\n  esac\nelif ((CURRENT == cmd+2)) && [[ $words[$cmd] == invoice && $words[$((cmd+1))] == example ]]; then\n");
            writeln!(output, "  compadd -- {EXAMPLES}").unwrap();
            output.push_str("else\n  _files\nfi");
        }
        "fish" => {
            writeln!(
                output,
                "complete -c arca -n '__fish_use_subcommand' -f -a '{top}'"
            )
            .unwrap();
            for (name, choices) in COMMAND_GROUPS {
                writeln!(output,"complete -c arca -n '__fish_seen_subcommand_from {name}; and not __fish_seen_subcommand_from {choices}' -a '{choices}'").unwrap();
            }
            write!(output,"complete -c arca -n '__fish_seen_subcommand_from invoice; and __fish_seen_subcommand_from example' -f -a '{EXAMPLES}'").unwrap();
        }
        _ => return Err("Elegí bash, zsh o fish.".into()),
    }
    Ok(output)
}
