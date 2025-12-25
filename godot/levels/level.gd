extends Node3D

@export var unit_to_order: Unit


func _input(event):
	if event.is_action_pressed("order_to_move"):
		var camera = get_viewport().get_camera_3d()
		var mouse_pos = get_viewport().get_mouse_position()
		var ray_origin = camera.project_ray_origin(mouse_pos)
		var ray_dir = camera.project_ray_normal(mouse_pos)
		var ray_length = 1000.0 # Adjust as needed

		var query = PhysicsRayQueryParameters3D.create(ray_origin, ray_origin + ray_dir * ray_length)
		# Optional: configure the query to only hit the terrain's physics layer
		var result = get_world_3d().direct_space_state.intersect_ray(query)

		if result:
			var target_position = Vector2(result.position.x, result.position.z)
			unit_to_order.order_to_move(target_position)
