--Workspace.Section1.Monster

game = Engine.game :: DataModel;
workspace = Engine.workspace :: Workspace;
LocalPlayer = Engine.Local :: Player;


local Monster = Engine.FindFirstChild(
    Engine.FindFirstChild(workspace , "Section1"),
    "Monster"
)

if Monster then
    for i,v in next , Engine.List(Monster) do
        local cube = Engine.FindFirstChild(v,'HumanoidRootPart');

        if cube and cube ~= 0 then
            local position = Engine.Position(cube);
            local tows = Engine.WorldToViewport(position);


            Drawing.Square(
                Vector2.new(75,75),
                tows,
                1,
                Color3.new(1,0,0),
                false
            );

            Drawing.Line(Vector2.new(0,0), tows, 1, Color3.new(1,1,0))

            Drawing.Text("MONSTER" , 14, tows + Vector2.new(0,-15) , Color3.new(1,1,1) , true);
        end;
    end;
end;
