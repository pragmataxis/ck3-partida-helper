select
	bm.tipo,
	bm.modifier_key,
	(select
		l.value
	from _localization l
	where lower(l.key) = lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_monthly_' || lower(bm.modifier_key)
        or lower(l.key) = 'mod_' || lower(bm.modifier_key) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
        or lower(l.key) = lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_monthly_' || lower(bm.trimmed_value)
        or lower(l.key) = 'mod_' || lower(bm.trimmed_value) || '_add'
        or lower(l.key) = 'game_concept_' || lower(bm.modifier_key)
	) as modifier_text,
	bm.parameter_key,
	bm.parameter_value,
	CASE
		WHEN bm.parameter_key = 'county_holder_dynasty_perk' THEN 'Has dynasty perk: ' ||
			(select l.value from _localization l 
				where l.key = bm.parameter_value
					or l.key = bm.parameter_value || '_name') || ' (' || bm.parameter_value || ')'
		WHEN bm.parameter_key = 'trade_good' THEN 'Has trade good potential: ' ||
			(select l.value from _localization l 
				where l.key = bm.parameter_value)
	ELSE
		(select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has tenet(s): '
				ELSE 'Has tenet(s): '
			END) || string_agg(l.value, ', ')
		from _tenet_parameters tp
		left join _localization l
			on lower(tp.tenet) = l.key
			or lower(tp.tenet) || '_name' = l.key
		where tp.parameter = bm.parameter_value
		group by tp.parameter

		UNION ALL

		select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has doctrine(s): '
				ELSE 'Has doctrine(s): '
			END) || string_agg(lgrupo.value||' - '|| lval.value, ', ')
		from _doctrine_parameters dp
		left join _localization lval
			on lower(dp.doctrine) = lval.key
			or lower(dp.doctrine) || '_name' = lval.key
		left join _localization lgrupo
			on lower(dp.grupo) = lgrupo.key
			or lower(dp.grupo) || '_name' = lgrupo.key
		where dp.parameter = bm.parameter_value
		group by dp.parameter

		UNION ALL

		select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has tradition(s): '
				ELSE 'Has tradition(s): '
			END) || string_agg(l.value, ', ')
		from _tradition_parameters tp
		left join _localization l
			on lower(tp.tradition) = l.key
			or lower(tp.tradition) || '_name' = l.key
		where tp.parameter = bm.parameter_value
		group by tp.parameter

		UNION ALL

		select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has pillar(s): '
				ELSE 'Has pillar(s): '
			END) || string_agg(ltipo.value||' - '|| lval.value, ', ')
		from _pillar_parameters pp
		left join _localization lval
			on lower(pp.pillar) = lval.key
			or lower(pp.pillar) || '_name' = lval.key
		left join _localization ltipo
			on lower(pp.tipo) = ltipo.key
			or lower(pp.tipo) || '_name' = ltipo.key
			or 'game_concept_' || lower(pp.tipo) = ltipo.key
		where pp.parameter = bm.parameter_value
		group by pp.parameter

    	UNION ALL

		select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has innovation(s): '
				ELSE 'Has innovation(s): '
			END) || string_agg(l.value, ', ')
		from _innovation_parameters ip
		left join _localization l
			on lower(ip.innovation) = l.key
			or lower(ip.innovation) || '_name' = l.key
		where ip.parameter = bm.parameter_value
		group by ip.parameter
		
		UNION ALL

		select
			(CASE
				WHEN bm.parameter_key = 'not_parameter' THEN 'NOT Has government(s): '
				ELSE 'Has government(s): '
			END) || string_agg(l.value, ', ')
		from _government_flags gf
		left join _localization l
			on lower(gf.government) = l.key
			or lower(gf.government) || '_name' = l.key
		where gf.flag = bm.parameter_value
		group by gf.flag)
	END AS parameter_text,
	bm.terrain_value,
	bm.is_coastal_value,
	bm.is_riverside_value,
	bm.trade_good,
	(select
		l.value
	from _localization l
	where lower(l.key) = lower(bm.trade_good)
	) as trade_good_text,
	bm.trade_good_requirements,
	COALESCE(sv.value, bm.modifier_value) as modifier_value
from 
-- Inner query for trimmed_value to exist
(select 
	*,
	CASE
		WHEN substr(inner_bm.modifier_key, -11) = '_chance_add'
			THEN concat(substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 11), '_add')
		WHEN substr(inner_bm.modifier_key, -4) = '_add'
			THEN substr(inner_bm.modifier_key, 1, length(inner_bm.modifier_key) - 4)
		WHEN inner_bm.modifier_key like '%fort_level%'
			THEN REPLACE(inner_bm.modifier_key, 'fort_level', 'holding_fort_level')
		WHEN inner_bm.modifier_key like '%cultural_head_fascination%'
			THEN REPLACE(inner_bm.modifier_key, 'cultural_head_fascination', 'cultural_fascination_innovation')    
		ELSE inner_bm.modifier_key
		END AS trimmed_value
	from _building_modifiers inner_bm
	where inner_bm.building = $1
) bm
left join _script_values sv on bm.modifier_value = sv.name
order by bm.tipo, bm.modifier_key, "modifier_value";