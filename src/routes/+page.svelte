<script lang="ts">
    import icon from "$lib/assets/app-icon_home.png";
</script>

<div class="home">
    <div class="home_container">
        <div class="left">
            <img src={icon} alt="icon" />
        </div>
        <div class="right">
            <h1>CK3 <span title="A single game run.">Partida</span> Planner</h1>
            <div class="versions">
                <div>v0.2.0</div>
                <div>Supported game version: 1.21</div>
            </div>
            <div class="description">
                <a href="settings">Configure your settings</a>
                and start <a href="generator/buildings">browsing the tables</a>
                or
                <a href="helpers/district_buildings_planner">
                    planning your holdings' buildings
                </a>.
            </div>
        </div>
    </div>
</div>

<style>
    .home {
        height: 90%;
        display: grid;
        align-items: center;

        .home_container {
            display: flex;
            align-items: center;
            justify-content: center;

            .left {
                text-align: end;
                height: 75%;
                img {
                    height: stretch;
                }
            }

            .right {
                display: flex;
                flex-direction: column;
                gap: 15px;

                h1 {
                    font-size: xxx-large;
                }

                .description {
                    max-width: 500px;
                    font-size: large;
                }
            }
        }
    }
</style>
