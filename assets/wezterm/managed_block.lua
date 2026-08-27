-- BEGIN AGCLIP MANAGED BLOCK
config = config or {}
config.keys = config.keys or {}

local ag_toast_timeout_ms = 8000

local function agclip_handle_paste(window, pane)
  local fg_process = tostring(pane:get_foreground_process_name() or "")
  local ok, info = pcall(pane.get_foreground_process_info, pane)
  if ok and info and info.argv then
    fg_process = table.concat(info.argv, " ")
  end

  local success, stdout, stderr = wezterm.run_child_process({
    "__AGCLIP_BINARY__",
    "hook",
    "wezterm",
    "--foreground-process",
    fg_process,
    "--cwd",
    tostring(pane:get_current_working_dir() or ""),
  })

  if not success then
    window:perform_action(wezterm.action.PasteFrom("Clipboard"), pane)
    return
  end

  local response = wezterm.json_parse(stdout)
  if response and response.action == "inject_text" and response.text then
    pane:send_paste(response.text)
  elseif response and response.action == "passthrough_key" then
    window:perform_action(wezterm.action.PasteFrom("Clipboard"), pane)
  elseif response and response.action == "error" and response.message then
    window:toast_notification("agclip", response.message, nil, ag_toast_timeout_ms)
    window:perform_action(wezterm.action.PasteFrom("Clipboard"), pane)
  else
    window:perform_action(wezterm.action.PasteFrom("Clipboard"), pane)
  end
end

table.insert(config.keys, {
  key = "v",
  mods = "CTRL",
  action = wezterm.action_callback(agclip_handle_paste),
})

table.insert(config.keys, {
  key = "v",
  mods = "CMD",
  action = wezterm.action_callback(agclip_handle_paste),
})
-- END AGCLIP MANAGED BLOCK
