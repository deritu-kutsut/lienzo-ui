# Lienzo UI Godot check (headless): loads every scene listed in res://lienzo_check.txt, instantiates it, checks that
# its script compiled and that every @onready reference found its node, and runs every generated _on_* handler once
# (the translated on-click code). Exit code 1 on any failure; Godot's own errors are caught by check.ps1 from the log.
extends SceneTree

var failures := 0
var checked := 0


func _initialize() -> void:
	_run.call_deferred()


func fail(scene: String, what: String) -> void:
	failures += 1
	printerr("LIENZO-CHECK FAIL ", scene, ": ", what)


func _run() -> void:
	var text := FileAccess.get_file_as_string("res://lienzo_check.txt")
	for line in text.split("\n", false):
		var parts := line.split("\t")
		var path := parts[0]
		var packed := load(path) as PackedScene
		if packed == null:
			fail(path, "the scene does not load")
			continue
		var inst := packed.instantiate()
		if inst == null:
			fail(path, "the scene does not instantiate")
			continue
		var script: Script = inst.get_script()
		if script == null or not script.can_instantiate():
			fail(path, "the root script is missing or did not compile")
		root.add_child(inst)
		await process_frame
		await process_frame
		for p in inst.get_property_list():
			if (p.usage & PROPERTY_USAGE_SCRIPT_VARIABLE) != 0 and p.type == TYPE_OBJECT and inst.get(p.name) == null:
				fail(path, "@onready var " + p.name + " found no node")
		var count := 0
		for m in inst.get_method_list():
			var name: String = m.name
			if not name.begins_with("_on_") or name.ends_with("_gui_input"):
				continue
			var args := []
			for a in m.args:
				match a.type:
					TYPE_BOOL: args.append(true)
					TYPE_FLOAT: args.append(0.5)
					TYPE_INT: args.append(0)
					TYPE_STRING: args.append("text")
					_: args.append(null)
			inst.callv(name, args)
			count += 1
		await process_frame
		inst.queue_free()
		await process_frame
		checked += 1
		print("ok ", path, " (", count, " handlers run)")
	print("LIENZO-CHECK checked ", checked, " scenes, ", failures, " failures")
	quit(1 if failures > 0 or checked == 0 else 0)
