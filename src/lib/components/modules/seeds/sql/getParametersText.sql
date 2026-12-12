select * from
(
select
	'rite doctrine' as "grupo",
	dp.parameter as "parameter_key",
	CASE 
		WHEN lg.value = ldoc.value THEN lg.value
		ELSE lg.value || ': ' || ldoc.value
	END as 'parameter_text'
from _doctrine_parameters dp
left join _localization lg on dp.grupo || '_name' = lg.key
left join _localization ldoc on dp.doctrine || '_name' = ldoc.key

UNION ALL

select 'rite tenet', tp.parameter, l.value from _tenet_parameters tp
left join _localization l on tp.tenet || '_name' = l.key

UNION ALL

select 'culture pillar', pp.parameter, lt.value || ': ' || lpil.value from _pillar_parameters pp
left join _localization lt on 'game_concept_' || pp.tipo = lt.key
left join _localization lpil on pp.pillar || '_name' = lpil.key

UNION ALL

select 'culture innovation', ip.parameter, l.value from _innovation_parameters ip
left join _localization l on ip.innovation = l.key

UNION ALL

select 'culture tradition', tp.parameter, l.value from _tradition_parameters tp
left join _localization l on tp.tradition || '_name' = l.key

UNION ALL

select 'government', gf.flag, l.value from _government_flags gf
left join _localization l on gf.government = l.key

UNION ALL

-- substr -1 es el nivel del legacy
select 'dynasty perk', dlp.perk, l.value || ' (' || substr(dlp.perk, -1) || ')' from _dynasty_legacy_perks dlp
left join _localization l on dlp.legacy_track || '_name' = l.key
)