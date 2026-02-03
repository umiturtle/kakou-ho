import kakou_simulate

x = kakou_simulate.sum_as_string(1, 2)
params = kakou.SimParams()
final_distance, max_velocity, log_json = kakou.run_simulation(config, params, True)

print(x+"3")
