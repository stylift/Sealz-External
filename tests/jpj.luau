local LocalPlayer = Engine.LocalPlayer;

local PlayerGui = Engine.FindFirstChild(LocalPlayer , "PlayerGui");
local Fr3 = Engine.FindFirstChild(PlayerGui , "Fr3");
local FishingUI = Engine.FindFirstChild(Fr3 , "FishingUI");

local GateActive = Engine.FindFirstChild(FishingUI , "GateActive");
local Press = false;

if GateActive then
	local GateFrame = Engine.FindFirstChild(GateActive , "GateFrame");
	local GateLabel = Engine.FindFirstChild(GateFrame , "GateLabel");
	local FishLabel = Engine.FindFirstChild(GateFrame , "FishLabel");

	local Pos1 = Engine.Position(GateLabel);
	local Pos2 = Engine.Position(FishLabel);
	local Size = Engine.Size(GateLabel);
	
	local result = (Pos1.X + (Size.X / 2)) - Pos2.X;

	if result < 1 then
	    Input.MouseDown(1)
		Press = true;
	else
		Input.MouseUp(1);
	end;

	Drawing.Text("MOUSE DOWN: "..tostring(Press).."\nDISTANCE: "..tostring(result).."\nSIZE: "..tostring(Size.X).."\nTARGET: "..tostring(Pos2.X) , 14 , Vector2.new(45,80) , Color3.new(1,1,1) , false)
end;
