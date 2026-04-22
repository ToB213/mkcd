function mkcd
  set -l dir (mkcd-bin $argv); or return $status
  builtin cd $dir; or return $status
  if command -q zoxide
    zoxide add $dir
  end
end
