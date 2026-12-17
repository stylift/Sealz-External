game = Engine.game :: DataModel;
workspace = Engine.workspace :: Workspace;
LocalPlayer = Engine.Local :: Player;


local ReplicatedStorage = Engine.FindFirstChildOfClass(game,"ReplicatedStorage");


local Sec1 , Sec7 , last_game;

for i,v in next , Engine.List(workspace) do
    if Engine.Class(v) == "Folder" then
        local fake_rat = Engine.FindFirstChild(v , "AISpawn");
        local Checkpoint2 = Engine.FindFirstChild(v,"Disposals");
        local OxygenTanks = Engine.FindFirstChild(v,"Elevators");

        if fake_rat then
            Sec1 = v;
        end;

        if Checkpoint2  then
            Sec7 = v;
        end;

        if OxygenTanks then
            last_game = v;
        end;
    end;
end;

if Sec1 then

    local monster , rat_folder;
        
    for i,v in next , Engine.List(Sec1) do
        if Engine.Class(v) == "Folder" then
            local cs = Engine.List(v);

            local onec = cs[1];

            if onec and onec ~= 0 and Engine.Class(onec) == "Model" and #cs == 1 and Engine.FindFirstChild(onec , "Humanoid") ~= 0 then
                monster = onec;
            end
            
            if onec and onec ~= 0 and Engine.Class(onec) == "Model" and #cs <= 3 and Engine.FindFirstChild(onec , "Cube") ~= 0 then
                rat_folder = v;
            end;
        end;
    end;

    ------------------------------- ESP RATS -------------------------------
    if rat_folder and rat_folder ~= 0 then
        for i,v in next , Engine.List(rat_folder) do
            if Engine.Class(v) == "Model" then
                local cube = Engine.FindFirstChild(v,'Cube');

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

                    Drawing.Text("[ RAT [ "..tostring(i).." ] ]" , 14, tows + Vector2.new(0,-15) , Color3.new(1,1,1) , true);
                end;
            end;
        end;
    end;

    ------------------------------- ESP RIN -------------------------------

    if monster and monster ~= 0 and Engine.Class(monster) == "Model" then
        local HumanoidRootPart = Engine.FindFirstChild(monster , "HumanoidRootPart");

        if HumanoidRootPart ~= 0 then
            local position = Engine.Position(HumanoidRootPart);
            local tows = Engine.WorldToViewport(position);


            Drawing.Square(
                Vector2.new(45,94),
                tows,
                1,
                Color3.new(1,0,0),
                false
            );

            Drawing.Line(Vector2.new(0,0), tows, 1, Color3.new(1,0,0))
            Drawing.Text("RIN" , 14, tows + Vector2.new(0,-15) , Color3.new(1, 0, 0) , true);
        end;  
    end;  
end;

Drawing.Text("TUFF BIO" , 14, Vector2.new(15,15) , Color3.new(1, 1, 1) , false);
