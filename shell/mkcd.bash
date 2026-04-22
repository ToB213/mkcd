mkcd() {
  local dir
  dir=$(mkcd-bin "$@") || return $?
  builtin cd "$dir" || return $?
  command -v zoxide > /dev/null 2>&1 && zoxide add "$dir"
  return 0
}
