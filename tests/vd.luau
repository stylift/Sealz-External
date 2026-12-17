
_G.Skillcheck = false;

local VisibleOffset = 0x595;
local Client = Engine.LocalPlayer;

local PlayerGui = Engine.FindFirstChild(Client , "PlayerGui");

if PlayerGui then
	local SkillCheckPromptGui = Engine.FindFirstChild(PlayerGui , "SkillCheckPromptGui");

	if SkillCheckPromptGui then
		local Check = Engine.FindFirstChild(SkillCheckPromptGui , "Check");

		local IsVisible = Memory.read(Memory.Type.bool , Check + VisibleOffset);

		if IsVisible then
			local Line = Engine.FindFirstChild(Check , "Line");
			local Goal = Engine.FindFirstChild(Check , "Goal");
            
			local IsInTrap = Memory.read(Memory.Type.bool , Goal + VisibleOffset);

            if IsInTrap then
                local LineRotation = Engine.Rotation(Line);
                local TrapPerfect = Engine.FindFirstChild(Check , "TrapPerfect");
                local TrapGoal = Engine.FindFirstChild(Check , "TrapGoal");

                local IsPerfectOnly = Memory.read(Memory.Type.bool , TrapPerfect + VisibleOffset);

                local startingRotation = LineRotation
                local rotationOffset = IsPerfectOnly and Engine.Rotation(TrapPerfect) or Engine.Rotation(TrapGoal);

                local rotation = LineRotation;
                local perfect_start = 102 + rotationOffset;
                local perfect_end = 116 + rotationOffset;
                local goodEnd = 140 + rotationOffset;

                local CanPress = (perfect_start <= rotation and rotation <= perfect_end) or (not IsPerfectOnly and perfect_end < rotation and rotation <= goodEnd);

                if CanPress and not _G.Skillcheck then
                    Input.KeyDown("Space");
                    _G.Skillcheck  = true;
                elseif _G.Skillcheck then
                    Input.KeyUp("Space");
                    _G.Skillcheck = false;
                end;
            else
                local Rotation = Engine.Rotation(Line);
                local GoalRot = Engine.Rotation(Goal);

                local v1 = 116 + GoalRot;
                local v2 = 159 + GoalRot;
                
                local good = v1 < Rotation and Rotation <= v2;
                local great = 102 + GoalRot <= Rotation and Rotation <= v1;

                if (good or great) and not _G.Skillcheck then
                    Input.KeyDown("Space");
                    _G.Skillcheck  = true;
                elseif _G.Skillcheck then
                    Input.KeyUp("Space");
                    _G.Skillcheck = false;
                end;
            end;
		end;
	end;
end;
