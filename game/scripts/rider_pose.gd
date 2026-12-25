class_name RiderPose extends SkeletonModifier3D
## Розводить стегна вершниці, щоб вона сиділа в сідлі.
func _process_modification() -> void:
	var sk := get_skeleton()
	for s in [["thigh_l", 1.0], ["thigh_r", -1.0]]:
		var i := sk.find_bone(s[0])
		var g := sk.get_bone_global_pose(i)
		g.basis = Basis(Vector3.BACK, deg_to_rad(30.0 * s[1])) * Basis(Vector3.RIGHT, deg_to_rad(28)) * g.basis
		sk.set_bone_global_pose(i, g)
	for s in ["calf_l", "calf_r"]:
		var i := sk.find_bone(s)
		var g := sk.get_bone_global_pose(i)
		g.basis = Basis(Vector3.RIGHT, deg_to_rad(18)) * g.basis
		sk.set_bone_global_pose(i, g)
