<script lang="ts">
    import icon from "$lib/assets/app-icon_home.png";
</script>

<div class="home">
    <div class="left">
        <img src={icon} alt="icon" />
    </div>
    <div class="right">
        <h1>Home</h1>
        <div>
            <div>v0.2.0</div>
            <div>Supported game version: 1.21</div>
        </div>
    </div>
</div>

<style>
    .home {
        height: 75%;
        display: grid;
        align-items: center;
        grid-template-columns: 50% 50%;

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
            gap: 10px;
        }
    }
</style>
