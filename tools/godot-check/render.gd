# Lienzo UI Godot check (with a window): renders every scene listed in res://lienzo_check.txt into a SubViewport of
# the design's size and saves it as PNG. Usage:
#   Godot --path <project> --script res://render.gd -- <output folder> [group prefix] [portrait]
# "portrait" renders at the design's portrait size instead (height x width), to look at the portrait layout.
extends SceneTree


func _initialize() -> void:
	_run.call_deferred()


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	var out_dir: String = args[0] if args.size() > 0 else "user://renders"
	var prefix: String = args[1] if args.size() > 1 else ""
	var portrait := args.size() > 2 and args[2] == "portrait"
	DirAccess.make_dir_recursive_absolute(out_dir)
	var text := FileAccess.get_file_as_string("res://lienzo_check.txt")
	var saved := 0
	for line in text.split("\n", false):
		var parts := line.split("\t")
		if parts.size() < 4 or not parts[3].begins_with(prefix):
			continue
		var w := int(float(parts[1]))
		var h := int(float(parts[2]))
		if portrait:
			var t := w
			w = h
			h = t
		var packed := load(parts[0]) as PackedScene
		if packed == null:
			printerr("cannot load ", parts[0])
			continue
		var vp := SubViewport.new()
		vp.size = Vector2i(w, h)
		vp.transparent_bg = false
		vp.render_target_update_mode = SubViewport.UPDATE_ALWAYS
		root.add_child(vp)
		vp.add_child(packed.instantiate())
		for i in 4:
			await process_frame
		await RenderingServer.frame_post_draw
		var img := vp.get_texture().get_image()
		var file := out_dir.path_join(parts[3] + ("-portrait" if portrait else "") + ".png")
		if img.save_png(file) == OK:
			saved += 1
		vp.queue_free()
		await process_frame
	print("LIENZO-RENDER saved ", saved, " images in ", out_dir)
	quit(0 if saved > 0 else 1)
