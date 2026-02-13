# This file was created by TKO!, please do not modify!
#
# This activates the virtual environment for PowerShell

$script:SCRIPT_LOCATION = $MyInvocation.MyCommand.Path
$script:VENV_LOCATION = Split-Path -Path $SCRIPT_LOCATION
$script:VENV_ROOT = Resolve-Path (Join-Path -Path $VENV_LOCATION -ChildPath "..")

function global:deactivate([switch]$_Cleanup)
{
	if (Test-Path variable:_TKO_OLD_PATH)
	{
		$env:PATH = $variable:_TKO_OLD_PATH
		Remove-Variable -Name _TKO_OLD_PATH -Scope global
	}

	if (Test-Path function:_tko_old_prompt)
	{
		$function:prompt = $function:_tko_old_prompt
		Remove-Item function:_tko_old_prompt
	}

	if ($env:TKO_ENV)
	{
		Remove-Item env:TKO_ENV -ErrorAction SilentlyContinue
	}

	if (!$_Cleanup)
	{
		Remove-Item function:deactivate
	}
}

# clean up a previously configured TKO! env, if any
deactivate -_Cleanup

$env:TKO_ENV = $VENV_ROOT
New-Variable -Scope global -Name _TKO_OLD_PATH -Value $env:PATH

$env:PATH = (Join-Path -Path $VENV_LOCATION -ChildPath ".bin") + [System.IO.Path]::PathSeparator + $env:PATH

function global:_tko_old_prompt
{
}
$function:_tko_old_prompt = $function:prompt

function global:prompt
{
	$prev_value = & $function:_tko_old_prompt
	$env_name = Split-Path -Leaf $env:TKO_ENV
	("(tko: $env_name) ") + $prev_value
}

Write-Output "To leave the environment, run ``deactivate``."
